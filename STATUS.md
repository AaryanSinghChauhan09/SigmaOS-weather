# STATUS — SigmaOS-weather

**Maturity:** Beta
**Language:** Rust (serde/serde_json + thiserror)

## Implemented

- Open-Meteo forecast client: `forecast_url`, `http_get` (curl
  delegate, `-fsS --max-time 20`), `fetch`
- `parse_forecast` → typed `Forecast{timezone, Current, Vec<Day>}`;
  missing `current` rejected, daily arrays length-normalized
- Full WMO code table: `describe()` + `glyph()`
- Geocoding: `geocode_url`, `parse_geocode` → `Vec<GeoHit>`, `geocode`
- Renderers: `render_current`, `render_daily`, `to_json` (hand-rolled
  stable-key JSON), `doctor()`
- CLI: `current`/`forecast`/`search`/`parse`/`status`/`doctor`;
  coordinate validation (±90/±180), days clamp 1–16
- 14 tests (6 unit + 8 CLI incl. curl-failure via `/bin/false` stub)
- Live-verified against api.open-meteo.com: Berlin current, NYC
  3-day forecast, "New York" geocode — all correct

## Known limitations

- Metric units only; single provider; no alerts/minute forecast
- `SIGMAOS_WEATHER_URL` base override also rewrites geocode host via
  string replace (fixture/mirror use only)
- No caching/rate-limit handling beyond curl timeout

## Test evidence

`cargo test` — 14 passed.

## Next milestones

- `--units imperial`, reverse geocode, alerts endpoint
- Optional caching (XDG cache dir + TTL)
- Multiple providers with fallback
