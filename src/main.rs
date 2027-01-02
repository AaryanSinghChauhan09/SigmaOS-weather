#![forbid(unsafe_code)]

//! sigmaos-weather — weather forecast CLI (Open-Meteo).

use std::process::ExitCode;

use sigmaos_weather_lib as w;

fn usage() -> &'static str {
    "sigmaos-weather — weather forecast (Open-Meteo)\n\
     \n\
     USAGE:\n  \
       sigmaos-weather current <LAT> <LON> [DAYS]\n  \
       sigmaos-weather forecast <LAT> <LON> [DAYS] [--json]\n  \
       sigmaos-weather search <PLACE>\n  \
       sigmaos-weather parse <FILE.json> [--json]   (offline parse)\n  \
       sigmaos-weather status\n  \
       sigmaos-weather doctor\n\
     DAYS: forecast horizon 1-16 (default 7).\n  \
     Env: SIGMAOS_CURL (curl path), SIGMAOS_WEATHER_URL (API base).\n"
}

fn parse_ll(args: &[String]) -> Result<(f64, f64, u32, bool), String> {
    if args.len() < 3 {
        return Err(format!("need LAT LON\n{}", usage()));
    }
    let lat: f64 = args[1]
        .parse()
        .map_err(|_| format!("bad latitude '{}'", args[1]))?;
    let lon: f64 = args[2]
        .parse()
        .map_err(|_| format!("bad longitude '{}'", args[2]))?;
    if !(-90.0..=90.0).contains(&lat) || !(-180.0..=180.0).contains(&lon) {
        return Err("latitude must be ±90, longitude ±180".into());
    }
    let mut days = 7u32;
    let mut json = false;
    for a in &args[3..] {
        match a.as_str() {
            "--json" => json = true,
            s => {
                days = s.parse().map_err(|_| format!("bad days '{s}'"))?;
            }
        }
    }
    days = days.clamp(1, 16);
    Ok((lat, lon, days, json))
}

fn run() -> Result<ExitCode, String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first() else {
        return Err(format!("missing command\n{}", usage()));
    };
    if cmd == "-h" || cmd == "--help" {
        print!("{}", usage());
        return Ok(ExitCode::SUCCESS);
    }

    match cmd.as_str() {
        "current" | "forecast" => {
            let (lat, lon, days, json) = parse_ll(&args)?;
            let f = w::fetch(lat, lon, days).map_err(|e| e.to_string())?;
            if json {
                println!("{}", w::to_json(&f));
            } else {
                println!("# {},{} (tz {})", lat, lon, f.timezone);
                println!("{}", w::render_current(&f));
                if cmd == "forecast" {
                    for line in w::render_daily(&f) {
                        println!("{line}");
                    }
                }
            }
        }
        "search" => {
            let name = args
                .get(1)
                .ok_or_else(|| format!("need place name\n{}", usage()))?;
            let hits = w::geocode(name).map_err(|e| e.to_string())?;
            if hits.is_empty() {
                println!("no results for '{name}'");
            } else {
                for h in &hits {
                    println!(
                        "{:.4},{:.4}  {} ({}, {})  tz={} elev={:.0}m",
                        h.lat, h.lon, h.name, h.region, h.country, h.timezone, h.elevation
                    );
                }
            }
        }
        "parse" => {
            let file = args
                .get(1)
                .ok_or_else(|| format!("need FILE.json\n{}", usage()))?;
            let json = args.iter().any(|a| a == "--json");
            let text = std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
            let f = w::parse_forecast(&text).map_err(|e| e.to_string())?;
            if json {
                println!("{}", w::to_json(&f));
            } else {
                println!("{}", w::render_current(&f));
                for line in w::render_daily(&f) {
                    println!("{line}");
                }
            }
        }
        "status" => {
            let curl_ok = w::doctor()
                .iter()
                .any(|(n, ok, _)| n.starts_with("curl") && *ok);
            println!(
                "sigmaos-weather: {}",
                if curl_ok { "ready" } else { "curl missing" }
            );
        }
        "doctor" => {
            for (name, ok, detail) in w::doctor() {
                println!("{:<24} {} {}", name, if ok { "OK" } else { "FAIL" }, detail);
            }
        }
        other => return Err(format!("unknown command: {other}\n{}", usage())),
    }
    Ok(ExitCode::SUCCESS)
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(e) => {
            eprintln!("sigmaos-weather: {e}");
            ExitCode::from(2)
        }
    }
}
