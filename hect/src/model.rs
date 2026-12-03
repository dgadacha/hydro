//! What a test produces: statuses, assertions, and the context a test runs in.

use std::fmt::Display;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// Final status of a test in a report.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Status {
    Pass,
    Fail,
    /// The profile requires it, but no executable test exists yet.
    NotImplemented,
    /// The test exists but cannot run here (no window, no binary...).
    Blocked,
    Skipped,
    /// Out of the profile's scope.
    NotApplicable,
    /// The test could not give a verdict: crash, timeout, missing fixture,
    /// no assertion recorded. Never a PASS.
    Error,
    PendingManual,
}

impl Status {
    pub const ALL: [Status; 8] = [
        Status::Pass,
        Status::Fail,
        Status::NotImplemented,
        Status::Blocked,
        Status::Skipped,
        Status::NotApplicable,
        Status::Error,
        Status::PendingManual,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Status::Pass => "PASS",
            Status::Fail => "FAIL",
            Status::NotImplemented => "NOT_IMPLEMENTED",
            Status::Blocked => "BLOCKED",
            Status::Skipped => "SKIPPED",
            Status::NotApplicable => "NOT_APPLICABLE",
            Status::Error => "ERROR",
            Status::PendingManual => "PENDING_MANUAL",
        }
    }

    /// Worst of two runs of the same test: a repeat never hides a failure.
    pub fn worst(self, other: Status) -> Status {
        let rank = |s: Status| match s {
            Status::Error => 6,
            Status::Fail => 5,
            Status::Blocked => 4,
            Status::NotImplemented => 3,
            Status::PendingManual => 2,
            Status::Skipped | Status::NotApplicable => 1,
            Status::Pass => 0,
        };
        if rank(other) > rank(self) {
            other
        } else {
            self
        }
    }
}

/// One observed fact, compared with what was expected.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Assertion {
    pub name: String,
    pub expected: String,
    pub observed: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tolerance: Option<String>,
    pub passed: bool,
}

/// How a test run ended, as the test process reports it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Outcome {
    /// The test ran to its end; its assertions decide.
    Ran,
    Blocked,
    Error,
}

/// What the test process writes for the runner.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChildResult {
    pub id: String,
    pub outcome: Outcome,
    #[serde(default)]
    pub message: Option<String>,
    #[serde(default)]
    pub assertions: Vec<Assertion>,
    #[serde(default)]
    pub evidence: Vec<String>,
}

/// Why a test stopped before its end.
#[derive(Debug, Clone)]
pub enum Stop {
    Blocked(String),
    Error(String),
}

/// What a test sees while it runs.
pub struct Ctx {
    pub id: String,
    pub seed: u64,
    /// The `hect` folder: fixtures and profiles.
    pub hect_dir: PathBuf,
    /// Where the test may write evidence files (pictures, logs).
    pub evidence_dir: PathBuf,
    /// Tests that need a window report BLOCKED when this is set.
    pub headless: bool,
    pub assertions: Vec<Assertion>,
    pub evidence: Vec<String>,
}

impl Ctx {
    /// Records an assertion and returns whether it passed.
    pub fn check(
        &mut self,
        name: &str,
        passed: bool,
        expected: impl Display,
        observed: impl Display,
    ) -> bool {
        self.assertions.push(Assertion {
            name: name.into(),
            expected: expected.to_string(),
            observed: observed.to_string(),
            tolerance: None,
            passed,
        });
        passed
    }

    /// Records that `observed` is within `tolerance` of `expected`.
    pub fn near(&mut self, name: &str, observed: f64, expected: f64, tolerance: f64) -> bool {
        let passed = observed.is_finite() && (observed - expected).abs() <= tolerance;
        self.assertions.push(Assertion {
            name: name.into(),
            expected: format!("{expected:.4}"),
            observed: format!("{observed:.4}"),
            tolerance: Some(format!("±{tolerance}")),
            passed,
        });
        passed
    }

    /// A fixture folder of `hect/fixtures`. A missing one stops the test in ERROR.
    pub fn fixture(&self, name: &str) -> Result<PathBuf, Stop> {
        let path = self.hect_dir.join("fixtures").join(name);
        if path.exists() {
            Ok(path)
        } else {
            Err(Stop::Error(format!("fixture missing: {}", path.display())))
        }
    }

    /// Stops a test that needs a window when the run is headless.
    pub fn needs_window(&self) -> Result<(), Stop> {
        if self.headless {
            Err(Stop::Blocked(
                "needs a window and a GPU; --headless was given".into(),
            ))
        } else {
            Ok(())
        }
    }
}

/// A conformance test known to the runner.
#[derive(Clone, Copy)]
pub struct TestDef {
    pub id: &'static str,
    pub suite: &'static str,
    pub title: &'static str,
    /// Seconds before the runner kills the test process.
    pub timeout_s: u64,
    /// Runner self-checks: run only when asked by ID, never by a profile.
    pub control: bool,
    pub run: fn(&mut Ctx) -> Result<(), Stop>,
}
