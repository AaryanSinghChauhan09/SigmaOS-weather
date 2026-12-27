# SigmaOS-weather

Weather forecast client for SigmaOS — current conditions, daily
outlook, and place search via the free keyless **Open-Meteo** API,
fetched through a `curl` delegate (same pattern as other SigmaOS
network tools). Clean-room Rust, serde for JSON.

## Features

- `current <LAT> <LON>` — conditions: temp, feels-like, humidity,
  wind, precipitation, WMO weather code, day/night, timezone
- `forecast <LAT> <LON> [DAYS]` — current + N-day outlook (1–16,
  default 7)
- `search <PLACE>` — geocoding to coordinates (name, region, country,
  timezone, elevation)
- `parse <FILE.json>` — offline parse of a saved Open-Meteo response
- `--json` machine-readable output; `status`/`doctor` diagnostics
- Full WMO weather-code table (0–99) → description + glyph
- Env overrides: `SIGMAOS_CURL`, `SIGMAOS_WEATHER_URL`

## Usage

```sh
sigmaos-weather current 52.52 13.41
sigmaos-weather forecast 40.71 -74.0 5 --json
sigmaos-weather search "New York" | head -1
sigmaos-weather parse saved-response.json
```

## Known limitations

- Open-Meteo only (no WeatherAPI/OWM keys, no personal stations)
- No units toggle (metric only), no severe-weather alerts, no
  minute-level precipitation forecast
- Geocoding is name-search only (no reverse geocode yet)
- Requires `curl` and network access

## Development

```sh
cargo build && cargo test
cargo clippy --all-targets --all-features -- -D warnings
cargo fmt --check
```

MSRV: Rust 1.75. `#![forbid(unsafe_code)]`.
