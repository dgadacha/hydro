//! The runner tested from outside, as CI runs it: each control test breaks on
//! purpose and must give the expected status and exit code, never a PASS.

use std::path::PathBuf;
use std::process::Command;

use serde_json::Value;

fn out_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("hect-runner-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

/// Runs `hect` with these arguments; gives its exit code and its report.
fn hect(name: &str, args: &[&str]) -> (i32, Option<Value>) {
    let out = out_dir(name);
    let status = Command::new(env!("CARGO_BIN_EXE_hect"))
        .args(args)
        .arg("--out")
        .arg(&out)
        .status()
        .expect("hect starts");
    let report = std::fs::read_to_string(out.join("report.json"))
        .ok()
        .map(|text| serde_json::from_str(&text).expect("the report is JSON"));
    (status.code().unwrap_or(-1), report)
}

fn status_of(report: &Value, id: &str) -> String {
    report["tests"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["id"] == id)
        .unwrap_or_else(|| panic!("{id} is in the report"))["status"]
        .as_str()
        .unwrap()
        .to_owned()
}

fn control(id: &str) -> (i32, String, Value) {
    let (code, report) = hect(id, &["--id", id]);
    let report = report.unwrap_or_else(|| panic!("{id}: a report is written"));
    (code, status_of(&report, id), report)
}

#[test]
fn a_passing_control_passes_with_exit_0() {
    let (code, status, report) = control("HECT-CTL-001");
    assert_eq!((code, status.as_str()), (0, "PASS"));
    assert_eq!(report["exitCode"], 0);
    assert_eq!(
        report["qualification"]["qualified"], false,
        "no profile, no qualification"
    );
}

/// HECT-RUN-001: a wrong assertion fails with exit code 1.
#[test]
fn hect_run_001_a_wrong_assertion_fails_with_exit_1() {
    let (code, status, report) = control("HECT-CTL-002");
    assert_eq!((code, status.as_str()), (1, "FAIL"));
    let assertion = &report["tests"][0]["assertions"][0];
    assert_eq!(assertion["passed"], false);
    assert_eq!(assertion["expected"], "2");
    assert_eq!(assertion["observed"], "1");
    // A later true assertion does not make up for a false one.
    let (code, status, _) = control("HECT-CTL-009");
    assert_eq!((code, status.as_str()), (1, "FAIL"));
}

/// HECT-RUN-002: a panic, an abort and a timeout never give PASS.
#[test]
fn hect_run_002_a_crash_or_a_timeout_never_passes() {
    for id in ["HECT-CTL-003", "HECT-CTL-004", "HECT-CTL-005"] {
        let (code, status, report) = control(id);
        assert_eq!((code, status.as_str()), (1, "ERROR"), "{id}");
        assert!(
            report["tests"][0]["reason"].as_str().is_some(),
            "{id} says why"
        );
    }
    let (_, _, report) = control("HECT-CTL-005");
    let reason = report["tests"][0]["reason"].as_str().unwrap();
    assert!(reason.contains("timed out"), "{reason}");
}

/// HECT-RUN-003: a missing fixture gives ERROR, not PASS.
#[test]
fn hect_run_003_a_missing_fixture_is_an_error() {
    let (code, status, report) = control("HECT-CTL-006");
    assert_eq!((code, status.as_str()), (1, "ERROR"));
    let reason = report["tests"][0]["reason"].as_str().unwrap();
    assert!(reason.contains("fixture missing"), "{reason}");
}

#[test]
fn no_assertion_is_an_error_and_blocked_is_not_a_pass() {
    let (code, status, _) = control("HECT-CTL-007");
    assert_eq!((code, status.as_str()), (1, "ERROR"));
    let (code, status, _) = control("HECT-CTL-008");
    assert_eq!((code, status.as_str()), (1, "BLOCKED"));
}

#[test]
fn a_repeat_never_hides_a_failure() {
    let (code, report) = hect("repeat", &["--id", "HECT-CTL-002", "--repeat", "3"]);
    let report = report.unwrap();
    assert_eq!(code, 1);
    assert_eq!(report["tests"][0]["runs"], 3);
    assert_eq!(report["tests"][0]["status"], "FAIL");
}

#[test]
fn an_invalid_run_exits_2_without_a_report() {
    for (name, args) in [
        ("unknown-profile", &["--profile", "no-such-profile"][..]),
        ("bad-profile-name", &["--profile", "../core-3d"][..]),
        ("unknown-id", &["--id", "HECT-NOPE-001"][..]),
        ("unknown-argument", &["--frobnicate"][..]),
        (
            "id-outside-profile",
            &["--profile", "core-3d", "--id", "HECT-CTL-001"][..],
        ),
        ("bad-repeat", &["--id", "HECT-CTL-001", "--repeat", "0"][..]),
    ] {
        let (code, report) = hect(name, args);
        assert_eq!(code, 2, "{name}");
        assert!(report.is_none(), "{name}: no report");
    }
}

#[test]
fn controls_are_never_part_of_a_profile_or_of_all() {
    for args in [
        &["--profile", "core-3d", "--list"][..],
        &["--all", "--list"][..],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_hect"))
            .args(args)
            .output()
            .unwrap();
        assert!(output.status.success());
        let text = String::from_utf8(output.stdout).unwrap();
        assert!(!text.contains("HECT-CTL-"), "{args:?}");
    }
}

#[test]
fn a_required_test_without_code_is_not_implemented_and_fails_the_run() {
    let (code, report) = hect("missing", &["--profile", "core-3d", "--id", "HECT-BLD-002"]);
    let report = report.unwrap();
    assert_eq!(code, 1);
    assert_eq!(status_of(&report, "HECT-BLD-002"), "NOT_IMPLEMENTED");
    assert_eq!(report["qualification"]["qualified"], false);
    assert_eq!(report["profile"]["version"], "1.0.0");
}

#[test]
fn headless_blocks_what_needs_a_window() {
    let (code, report) = hect(
        "headless",
        &["--profile", "core-3d", "--id", "HECT-REN-001", "--headless"],
    );
    let report = report.unwrap();
    assert_eq!(code, 1);
    assert_eq!(status_of(&report, "HECT-REN-001"), "BLOCKED");
}
