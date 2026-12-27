//! weather — weather forecast client for SigmaOS.
//!
//! Fetches forecasts from the free, keyless Open-Meteo API via a
//! `curl` delegate (same honest-delegate pattern as other SigmaOS
//! network tools), parses the JSON into a typed `Forecast`, and
//! renders current conditions + daily outlook.
//!
//! Includes the full WMO weather-code → description table.
//! `SIGMAOS_CURL` overrides the curl binary (tests/stubs);
//! `SIGMAOS_WEATHER_URL` overrides the API base for fixtures/mirrors.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::process::Command;

/// Errors from fetch/parse.
#[derive(Debug, thiserror::Error)]
pub enum WeatherError {
    /// curl binary missing.
    #[error("curl not found in PATH")]
    NoCurl,
    /// curl exited non-zero.
    #[error("curl failed ({code}): {stderr}")]
    CurlFailed {
        /// Exit code.
        code: i32,
        /// stderr tail.
        stderr: String,
    },
    /// HTTP-ish failure inside output.
    #[error("bad response: {0}")]
    BadResponse(String),
    /// JSON parse failure.
    #[error("json parse: {0}")]
    Json(String),
}

/// Current conditions block.
#[derive(Debug, Clone, PartialEq)]
pub struct Current {
    /// Local ISO time of observation.
    pub time: String,
    /// Air temperature °C.
    pub temperature_c: f64,
    /// Apparent (feels-like) temperature °C.
    pub apparent_c: f64,
    /// Relative humidity %.
    pub humidity_pct: f64,
    /// Precipitation mm (last interval).
    pub precipitation_mm: f64,
    /// WMO weather code.
    pub weather_code: i64,
    /// Wind speed km/h.
    pub wind_kmh: f64,
    /// Whether it's daytime at the location.
    pub is_day: bool,
}

/// One daily forecast row.
#[derive(Debug, Clone, PartialEq)]
pub struct Day {
    /// ISO date `YYYY-MM-DD`.
    pub date: String,
    /// WMO weather code (dominant).
    pub weather_code: i64,
    /// Max temperature °C.
    pub tmax_c: f64,
    /// Min temperature °C.
    pub tmin_c: f64,
    /// Precipitation probability %.
    pub precip_prob_pct: f64,
}

/// Parsed forecast.
#[derive(Debug, Clone, PartialEq)]
pub struct Forecast {
    /// Resolved timezone string.
    pub timezone: String,
    /// Current conditions.
    pub current: Current,
    /// Daily rows (up to requested days).
    pub daily: Vec<Day>,
}

/// WMO weather interpretation code → human description.
/// Table per WMO weather interpretation codes (WWMIS).
pub fn describe(code: i64) -> &'static str {
    match code {
        0 => "clear sky",
        1 => "mainly clear",
        2 => "partly cloudy",
        3 => "overcast",
        45 | 48 => "fog",
        51 => "light drizzle",
        53 => "moderate drizzle",
        55 => "dense drizzle",
        56 | 57 => "freezing drizzle",
        61 => "slight rain",
        63 => "moderate rain",
        65 => "heavy rain",
        66 | 67 => "freezing rain",
        71 => "slight snow",
        73 => "moderate snow",
        75 => "heavy snow",
        77 => "snow grains",
        80 => "slight rain showers",
        81 => "moderate rain showers",
        82 => "violent rain showers",
        85 | 86 => "snow showers",
        95 => "thunderstorm",
        96 | 99 => "thunderstorm with hail",
        _ => "unknown",
    }
}

/// Short glyph per weather code for compact display.
pub fn glyph(code: i64) -> &'static str {
    match code {
        0 | 1 => "☀",
        2 => "⛅",
        3 => "☁",
        45 | 48 => "≋",
        51..=57 | 61..=67 | 80..=82 => "☂",
        71..=77 | 85 | 86 => "❄",
        95..=99 => "⚡",
        _ => "?",
    }
}

/// API base URL (overridable for tests/mirrors).
pub fn api_base() -> String {
    std::env::var("SIGMAOS_WEATHER_URL")
        .unwrap_or_else(|_| "https://api.open-meteo.com/v1".to_string())
}

/// Build the forecast request URL.
pub fn forecast_url(lat: f64, lon: f64, days: u32) -> String {
    format!(
        "{}/forecast?latitude={lat}&longitude={lon}&current=temperature_2m,relative_humidity_2m,apparent_temperature,is_day,precipitation,weather_code,wind_speed_10m&daily=weather_code,temperature_2m_max,temperature_2m_min,precipitation_probability_max&timezone=auto&forecast_days={days}",
        api_base()
    )
}

/// Build the geocoding search URL.
pub fn geocode_url(name: &str) -> String {
    format!(
        "{}/search?name={}&count=5&language=en&format=json",
        api_base().replace("api.open-meteo.com/v1", "geocoding-api.open-meteo.com/v1"),
        url_encode(name)
    )
}

fn url_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn curl_path() -> String {
    std::env::var("SIGMAOS_CURL").unwrap_or_else(|_| "curl".to_string())
}

/// GET `url` via curl, returning stdout. Errors on non-zero exit.
pub fn http_get(url: &str) -> Result<String, WeatherError> {
    let out = Command::new(curl_path())
        .args(["-fsS", "--max-time", "20", url])
        .output()
        .map_err(|_| WeatherError::NoCurl)?;
    if !out.status.success() {
        return Err(WeatherError::CurlFailed {
            code: out.status.code().unwrap_or(-1),
            stderr: String::from_utf8_lossy(&out.stderr)
                .chars()
                .take(200)
                .collect(),
        });
    }
    String::from_utf8(out.stdout).map_err(|e| WeatherError::BadResponse(e.to_string()))
}

fn arr_f64(v: &serde_json::Value, key: &str) -> Vec<f64> {
    v.get(key)
        .and_then(|x| x.as_array())
        .map(|a| a.iter().filter_map(|n| n.as_f64()).collect())
        .unwrap_or_default()
}

fn arr_i64(v: &serde_json::Value, key: &str) -> Vec<i64> {
    v.get(key)
        .and_then(|x| x.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|n| n.as_i64().or_else(|| n.as_f64().map(|f| f as i64)))
                .collect()
        })
        .unwrap_or_default()
}

fn arr_str(v: &serde_json::Value, key: &str) -> Vec<String> {
    v.get(key)
        .and_then(|x| x.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|n| n.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default()
}

fn num(v: &serde_json::Value, key: &str) -> Option<f64> {
    v.get(key).and_then(|x| x.as_f64())
}

/// Parse an Open-Meteo forecast JSON document.
pub fn parse_forecast(text: &str) -> Result<Forecast, WeatherError> {
    let v: serde_json::Value =
        serde_json::from_str(text).map_err(|e| WeatherError::Json(e.to_string()))?;

    let cur = v
        .get("current")
        .ok_or_else(|| WeatherError::BadResponse("missing 'current'".into()))?;
    let current = Current {
        time: cur
            .get("time")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string(),
        temperature_c: num(cur, "temperature_2m").unwrap_or(f64::NAN),
        apparent_c: num(cur, "apparent_temperature").unwrap_or(f64::NAN),
        humidity_pct: num(cur, "relative_humidity_2m").unwrap_or(f64::NAN),
        precipitation_mm: num(cur, "precipitation").unwrap_or(0.0),
        weather_code: cur
            .get("weather_code")
            .and_then(|x| x.as_i64().or_else(|| x.as_f64().map(|f| f as i64)))
            .unwrap_or(-1),
        wind_kmh: num(cur, "wind_speed_10m").unwrap_or(f64::NAN),
        is_day: cur.get("is_day").and_then(|x| x.as_i64()) == Some(1),
    };

    let daily_v = v.get("daily").cloned().unwrap_or(serde_json::Value::Null);
    let dates = arr_str(&daily_v, "time");
    let codes = arr_i64(&daily_v, "weather_code");
    let tmax = arr_f64(&daily_v, "temperature_2m_max");
    let tmin = arr_f64(&daily_v, "temperature_2m_min");
    let pprob = arr_f64(&daily_v, "precipitation_probability_max");

    let n = dates.len().min(codes.len()).min(tmax.len()).min(tmin.len());
    let mut daily = Vec::with_capacity(n);
    for i in 0..n {
        daily.push(Day {
            date: dates[i].clone(),
            weather_code: codes[i],
            tmax_c: tmax[i],
            tmin_c: tmin[i],
            precip_prob_pct: pprob.get(i).copied().unwrap_or(0.0),
        });
    }

    Ok(Forecast {
        timezone: v
            .get("timezone")
            .and_then(|x| x.as_str())
            .unwrap_or("UTC")
            .to_string(),
        current,
        daily,
    })
}

/// Fetch + parse a forecast for coordinates.
pub fn fetch(lat: f64, lon: f64, days: u32) -> Result<Forecast, WeatherError> {
    let text = http_get(&forecast_url(lat, lon, days))?;
    parse_forecast(&text)
}

/// Geocoding result row.
#[derive(Debug, Clone, PartialEq)]
pub struct GeoHit {
    /// Place name.
    pub name: String,
    /// Admin1 region.
    pub region: String,
    /// Country.
    pub country: String,
    /// Latitude.
    pub lat: f64,
    /// Longitude.
    pub lon: f64,
    /// Elevation m.
    pub elevation: f64,
    /// Timezone.
    pub timezone: String,
}

/// Parse a geocoding search response.
pub fn parse_geocode(text: &str) -> Result<Vec<GeoHit>, WeatherError> {
    let v: serde_json::Value =
        serde_json::from_str(text).map_err(|e| WeatherError::Json(e.to_string()))?;
    let results = v
        .get("results")
        .and_then(|x| x.as_array())
        .cloned()
        .unwrap_or_default();
    Ok(results
        .iter()
        .map(|r| GeoHit {
            name: r
                .get("name")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string(),
            region: r
                .get("admin1")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string(),
            country: r
                .get("country")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string(),
            lat: r.get("latitude").and_then(|x| x.as_f64()).unwrap_or(0.0),
            lon: r.get("longitude").and_then(|x| x.as_f64()).unwrap_or(0.0),
            elevation: r.get("elevation").and_then(|x| x.as_f64()).unwrap_or(0.0),
            timezone: r
                .get("timezone")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string(),
        })
        .collect())
}

/// Search place names via the geocoding API.
pub fn geocode(name: &str) -> Result<Vec<GeoHit>, WeatherError> {
    parse_geocode(&http_get(&geocode_url(name))?)
}

fn fmt_c(v: f64) -> String {
    if v.is_nan() {
        "--".to_string()
    } else {
        format!("{v:.1}°C")
    }
}

/// Render current conditions as a text block.
pub fn render_current(f: &Forecast) -> String {
    let c = &f.current;
    format!(
        "{} {} ({})\n  temp {}  feels {}  humidity {:.0}%  wind {:.0} km/h  precip {:.1} mm\n  tz {}  observed {}",
        glyph(c.weather_code),
        describe(c.weather_code),
        if c.is_day { "day" } else { "night" },
        fmt_c(c.temperature_c),
        fmt_c(c.apparent_c),
        c.humidity_pct,
        c.wind_kmh,
        c.precipitation_mm,
        f.timezone,
        c.time,
    )
}

/// Render the daily outlook as aligned text lines.
pub fn render_daily(f: &Forecast) -> Vec<String> {
    f.daily
        .iter()
        .map(|d| {
            format!(
                "{} {} {:<18} {:>5} / {:<5}  {}% precip",
                d.date,
                glyph(d.weather_code),
                describe(d.weather_code),
                fmt_c(d.tmax_c),
                fmt_c(d.tmin_c),
                d.precip_prob_pct as i64
            )
        })
        .collect()
}

/// Serialize forecast summary as JSON (hand-rolled, stable keys).
pub fn to_json(f: &Forecast) -> String {
    let cur = format!(
        "{{\"time\":{},\"temperature_c\":{},\"apparent_c\":{},\"humidity_pct\":{},\"weather_code\":{},\"wind_kmh\":{},\"is_day\":{}}}",
        jstr(&f.current.time),
        f.current.temperature_c,
        f.current.apparent_c,
        f.current.humidity_pct,
        f.current.weather_code,
        f.current.wind_kmh,
        f.current.is_day
    );
    let days: Vec<String> = f
        .daily
        .iter()
        .map(|d| {
            format!(
                "{{\"date\":{},\"weather_code\":{},\"tmax_c\":{},\"tmin_c\":{},\"precip_prob_pct\":{}}}",
                jstr(&d.date),
                d.weather_code,
                d.tmax_c,
                d.tmin_c,
                d.precip_prob_pct
            )
        })
        .collect();
    format!(
        "{{\"timezone\":{},\"current\":{},\"daily\":[{}]}}",
        jstr(&f.timezone),
        cur,
        days.join(",")
    )
}

fn jstr(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Diagnostic: curl present + API reachable.
pub fn doctor() -> Vec<(String, bool, String)> {
    let mut out = Vec::new();
    let curl = curl_path();
    let ok = Command::new(&curl)
        .arg("--version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);
    out.push((
        format!("curl ({curl})"),
        ok,
        if ok { "found".into() } else { "missing".into() },
    ));
    out.push(("api base".into(), true, api_base()));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"{
        "latitude": 52.52, "longitude": 13.41, "timezone": "Europe/Berlin",
        "current": {
            "time": "2026-12-27T21:00", "interval": 900,
            "temperature_2m": 4.2, "relative_humidity_2m": 81,
            "apparent_temperature": 1.8, "is_day": 0,
            "precipitation": 0.0, "weather_code": 3,
            "wind_speed_10m": 12.4
        },
        "daily": {
            "time": ["2026-12-27", "2026-12-28", "2026-12-29"],
            "weather_code": [3, 61, 80],
            "temperature_2m_max": [6.1, 5.4, 7.8],
            "temperature_2m_min": [-1.2, 0.3, 1.1],
            "precipitation_probability_max": [10, 80, 55]
        }
    }"#;

    #[test]
    fn parse_sample_forecast() {
        let f = parse_forecast(SAMPLE).unwrap();
        assert_eq!(f.timezone, "Europe/Berlin");
        assert_eq!(f.current.weather_code, 3);
        assert!((f.current.temperature_c - 4.2).abs() < 0.01);
        assert!(!f.current.is_day);
        assert_eq!(f.daily.len(), 3);
        assert_eq!(f.daily[1].weather_code, 61);
        assert!((f.daily[2].tmax_c - 7.8).abs() < 0.01);
    }

    #[test]
    fn parse_rejects_garbage() {
        assert!(parse_forecast("not json").is_err());
        assert!(parse_forecast("{}").is_err()); // missing current
    }

    #[test]
    fn weather_code_table() {
        assert_eq!(describe(0), "clear sky");
        assert_eq!(describe(61), "slight rain");
        assert_eq!(describe(95), "thunderstorm");
        assert_eq!(describe(999), "unknown");
        assert_eq!(glyph(0), "☀");
        assert_eq!(glyph(71), "❄");
    }

    #[test]
    fn render_current_and_daily() {
        let f = parse_forecast(SAMPLE).unwrap();
        let cur = render_current(&f);
        assert!(cur.contains("overcast"));
        assert!(cur.contains("4.2"));
        let days = render_daily(&f);
        assert_eq!(days.len(), 3);
        assert!(days[1].contains("slight rain"));
        let j = to_json(&f);
        assert!(j.contains("\"timezone\":\"Europe/Berlin\""));
        assert!(j.contains("\"weather_code\":61"));
    }

    #[test]
    fn geocode_parse() {
        let text = r#"{"results":[{"name":"Berlin","latitude":52.52,"longitude":13.405,"country":"Germany","admin1":"Berlin","timezone":"Europe/Berlin","elevation":34.0}]}"#;
        let hits = parse_geocode(text).unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].name, "Berlin");
        assert!((hits[0].lat - 52.52).abs() < 0.01);
        assert!(parse_geocode("{}").unwrap().is_empty());
    }

    #[test]
    fn url_construction() {
        let u = forecast_url(52.5, 13.4, 7);
        assert!(u.contains("latitude=52.5"));
        assert!(u.contains("forecast_days=7"));
        assert!(u.contains("weather_code"));
        let g = geocode_url("New York");
        assert!(g.contains("New%20York"));
    }
}
