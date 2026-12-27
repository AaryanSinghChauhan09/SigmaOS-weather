//! Integration tests for sigmaos-weather CLI.

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static N: AtomicUsize = AtomicUsize::new(0);

const SAMPLE_JSON: &str = r#"{
    "latitude": 52.52, "longitude": 13.41, "timezone": "Europe/Berlin",
    "current": {
        "time": "2026-12-27T21:00", "interval": 900,
        "temperature_2m": 4.2, "relative_humidity_2m": 81,
        "apparent_temperature": 1.8, "is_day": 0,
        "precipitation": 0.0, "weather_code": 3,
        "wind_speed_10m": 12.4
    },
    "daily": {
        "time": ["2026-12-27", "2026-12-28"],
        "weather_code": [3, 61],
        "temperature_2m_max": [6.1, 5.4],
        "temperature_2m_min": [-1.2, 0.3],
        "precipitation_probability_max": [10, 80]
    }
}"#;

fn fixture(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!(
        "weather-test-{}-{}-{}",
        std::process::id(),
        tag,
        N.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&d).unwrap();
    d
}

fn run(args: &[&str]) -> (bool, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_sigmaos-weather"))
        .args(args)
        .output()
        .unwrap();
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn parse_offline_file() {
    let d = fixture("parse");
    let f = d.join("w.json");
    fs::write(&f, SAMPLE_JSON).unwrap();
    let (ok, out, _) = run(&["parse", f.to_str().unwrap()]);
    assert!(ok);
    assert!(out.contains("overcast"), "{out}");
    assert!(out.contains("4.2"), "{out}");
    assert!(out.contains("2026-12-28"), "{out}");
    fs::remove_dir_all(&d).ok();
}

#[test]
fn parse_json_output() {
    let d = fixture("parsejson");
    let f = d.join("w.json");
    fs::write(&f, SAMPLE_JSON).unwrap();
    let (ok, out, _) = run(&["parse", f.to_str().unwrap(), "--json"]);
    assert!(ok);
    assert!(out.contains("\"timezone\":\"Europe/Berlin\""), "{out}");
    assert!(out.contains("\"weather_code\":61"), "{out}");
    fs::remove_dir_all(&d).ok();
}

#[test]
fn parse_bad_file_errors() {
    let d = fixture("bad");
    let f = d.join("bad.json");
    fs::write(&f, "{not json").unwrap();
    let (ok, _, err) = run(&["parse", f.to_str().unwrap()]);
    assert!(!ok);
    assert!(err.contains("json parse") || err.contains("parse"), "{err}");
    fs::remove_dir_all(&d).ok();
}

#[test]
fn bad_coordinates_rejected() {
    let (ok, _, err) = run(&["current", "999", "0"]);
    assert!(!ok);
    assert!(err.contains("latitude"), "{err}");
    let (ok, _, err) = run(&["current", "abc", "0"]);
    assert!(!ok);
    assert!(err.contains("latitude"), "{err}");
}

#[test]
fn missing_file_errors() {
    let (ok, _, err) = run(&["parse", "/nonexistent/x.json"]);
    assert!(!ok);
    assert!(
        err.contains("No such file") || err.contains("nonexistent"),
        "{err}"
    );
}

#[test]
fn status_and_doctor() {
    let (ok, out, _) = run(&["status"]);
    assert!(ok);
    assert!(out.contains("sigmaos-weather"));
    let (ok, out, _) = run(&["doctor"]);
    assert!(ok);
    assert!(out.contains("curl"));
    assert!(out.contains("api base"));
}

#[test]
fn unknown_command() {
    let (ok, _, err) = run(&["frobnicate"]);
    assert!(!ok);
    assert!(err.contains("unknown command"));
}

#[test]
fn curl_failure_surfaces() {
    // SIGMAOS_CURL pointing at false → fetch must fail cleanly.
    let out = Command::new(env!("CARGO_BIN_EXE_sigmaos-weather"))
        .args(["current", "52.5", "13.4"])
        .env("SIGMAOS_CURL", "/bin/false")
        .output()
        .unwrap();
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("curl failed"), "{err}");
}
