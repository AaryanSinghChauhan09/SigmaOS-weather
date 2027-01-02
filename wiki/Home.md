# SigmaOS-weather

Weather forecast client — Open-Meteo current/forecast/search via curl delegate

**Status:** Beta · stability `beta` · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `sigmaos-weather`, `weather_client`
- **Depends on:** `curl`
- **Test evidence:** `14 tests (6 unit + 8 CLI); live-verified vs api.open-meteo.com (Berlin/NYC/geocode); clippy -D warnings clean`
- **Next milestone:** Imperial units, reverse geocode, alerts, caching

## Overview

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

## See Also

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-weather)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
