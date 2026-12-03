//! The machine-readable report and its summary.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;

use crate::model::{Assertion, Status};
use crate::profile::Requirement;

pub const REPORT_SCHEMA: u32 = 1;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TestReport {
    pub id: String,
    pub suite: String,
    pub title: String,
    /// From the profile; absent when the test was picked by ID or `--all`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requirement: Option<Requirement>,
    /// Counted for the exit code and the conformance figures.
    pub required: bool,
    pub status: Status,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    pub runs: u32,
    /// Repeated runs did not all give the same status.
    pub flaky: bool,
    pub duration_ms: u128,
    pub assertions: Vec<Assertion>,
    pub evidence: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub log: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileRef {
    pub id: String,
    pub version: String,
    pub state: String,
    /// The profile and every profile it includes, with their versions.
    pub chain: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Selection {
    pub profile: Option<String>,
    pub suite: Option<String>,
    pub id: Option<String>,
    pub all: bool,
    pub headless: bool,
    pub repeat: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Environment {
    pub commit: Option<String>,
    /// The working tree had changes that are not in `commit`.
    pub dirty: Option<bool>,
    pub os: String,
    pub os_version: Option<String>,
    pub arch: String,
    pub cpu: Option<String>,
    pub build: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    pub counts: BTreeMap<&'static str, usize>,
    pub required: usize,
    pub required_pass: usize,
    /// Required tests that gave a verdict (PASS or FAIL) / required tests.
    pub execution_coverage: Option<f64>,
    /// Required tests that PASS / required tests.
    pub conformance: Option<f64>,
    /// PASS / (PASS + FAIL + ERROR), over every test that ran.
    pub executed_pass_rate: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Qualification {
    pub qualified: bool,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub schema_version: u32,
    pub hect_version: &'static str,
    pub profile: Option<ProfileRef>,
    pub selection: Selection,
    pub environment: Environment,
    pub seed: u64,
    pub started_at: String,
    pub duration_ms: u128,
    pub tests: Vec<TestReport>,
    pub summary: Summary,
    pub qualification: Qualification,
    pub exit_code: u8,
}

fn ratio(part: usize, whole: usize) -> Option<f64> {
    (whole > 0).then(|| part as f64 / whole as f64)
}

pub fn summarize(tests: &[TestReport]) -> Summary {
    let mut counts: BTreeMap<&'static str, usize> =
        Status::ALL.iter().map(|s| (s.label(), 0)).collect();
    for test in tests {
        *counts.entry(test.status.label()).or_default() += 1;
    }
    let required: Vec<&TestReport> = tests.iter().filter(|t| t.required).collect();
    let required_pass = required.iter().filter(|t| t.status == Status::Pass).count();
    let evaluated = required
        .iter()
        .filter(|t| matches!(t.status, Status::Pass | Status::Fail))
        .count();
    let executed = tests
        .iter()
        .filter(|t| matches!(t.status, Status::Pass | Status::Fail | Status::Error))
        .count();
    let passed = tests.iter().filter(|t| t.status == Status::Pass).count();
    Summary {
        counts,
        required: required.len(),
        required_pass,
        execution_coverage: ratio(evaluated, required.len()),
        conformance: ratio(required_pass, required.len()),
        executed_pass_rate: ratio(passed, executed),
    }
}

fn output(command: &str, args: &[&str], dir: &Path) -> Option<String> {
    let out = Command::new(command)
        .args(args)
        .current_dir(dir)
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

pub fn environment(repo: &Path) -> Environment {
    let commit = output("git", &["rev-parse", "HEAD"], repo);
    let dirty = output("git", &["status", "--porcelain"], repo).map(|s| !s.is_empty());
    let (os_version, cpu) = if cfg!(target_os = "macos") {
        (
            output("sw_vers", &["-productVersion"], repo),
            output("sysctl", &["-n", "machdep.cpu.brand_string"], repo),
        )
    } else {
        (None, None)
    };
    Environment {
        commit,
        dirty,
        os: std::env::consts::OS.into(),
        os_version,
        arch: std::env::consts::ARCH.into(),
        cpu,
        build: if cfg!(debug_assertions) {
            "debug"
        } else {
            "release"
        }
        .into(),
    }
}

/// `SystemTime` as an RFC 3339 UTC date, without a date library.
pub fn utc(time: SystemTime) -> String {
    let secs = time.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs()) as i64;
    let (days, rest) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    // Civil date from days since 1970-01-01 (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        rest / 3600,
        rest % 3600 / 60,
        rest % 60
    )
}

/// Writes the report next to a temporary file, then renames it: a reader
/// never sees half a report.
pub fn write(report: &Report, path: &Path) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let text = serde_json::to_string_pretty(report).map_err(|e| e.to_string())?;
    let temporary = path.with_extension("json.tmp");
    std::fs::write(&temporary, text + "\n").map_err(|e| format!("{}: {e}", temporary.display()))?;
    std::fs::rename(&temporary, path).map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn dates_are_utc_rfc3339() {
        assert_eq!(utc(UNIX_EPOCH), "1970-01-01T00:00:00Z");
        // 2026-12-04T09:13:00Z
        let time = UNIX_EPOCH + Duration::from_secs(1_796_375_580);
        assert_eq!(utc(time), "2026-12-04T09:13:00Z");
        let leap = UNIX_EPOCH + Duration::from_secs(951_782_400);
        assert_eq!(utc(leap), "2000-02-29T00:00:00Z");
    }

    #[test]
    fn nothing_required_gives_no_ratio() {
        let summary = summarize(&[]);
        assert_eq!(summary.conformance, None);
        assert_eq!(summary.execution_coverage, None);
        assert_eq!(summary.executed_pass_rate, None);
    }
}
