//! HECT, the Hydro Engine Conformance Test runner.
//!
//! Each test runs in its own process: a crash, an abort or a hang ends that
//! process, never the run, and is never counted as a PASS. Exit codes: 0 when
//! every required test passes, 1 when one does not, 2 when the run itself is
//! invalid (bad arguments, unknown profile, unreadable manifest, report not
//! written).

mod harness;
mod model;
mod profile;
mod report;
mod suites;

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::time::{Duration, Instant, SystemTime};

use model::{ChildResult, Ctx, Outcome, Status, Stop, TestDef};
use profile::Requirement;
use report::{ProfileRef, Qualification, Report, Selection, TestReport};

const USAGE: &str = "usage: hect [--profile <name> | --all | --id <HECT-...>] [options]

  --profile <name>   run a versioned profile of hect/spec/profiles (default: core-3d)
  --all              run every registered test, each one required
  --id <ID>          run one test (with --profile: one test of that profile)
  --suite <name>     keep only the tests of one suite
  --headless         tests that need a window report BLOCKED
  --seed <n>         seed given to every test (default 42)
  --repeat <n>       run each test n times; any failing run fails the test
  --out <dir>        logs, evidence and default report (default: artifacts/hect)
  --report <file>    JSON report path (default: <out>/report.json)
  --list             list the tests of the selection without running them";

struct Options {
    profile: Option<String>,
    all: bool,
    id: Option<String>,
    suite: Option<String>,
    headless: bool,
    seed: u64,
    repeat: u32,
    out: PathBuf,
    report: Option<PathBuf>,
    list: bool,
}

fn hect_dir() -> PathBuf {
    std::env::var_os("HECT_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")))
}

fn repo_dir() -> PathBuf {
    let hect = hect_dir();
    hect.parent().map_or(hect.clone(), Path::to_path_buf)
}

fn parse(args: &[String]) -> Result<Options, String> {
    let mut options = Options {
        profile: None,
        all: false,
        id: None,
        suite: None,
        headless: false,
        seed: 42,
        repeat: 1,
        out: repo_dir().join("artifacts/hect"),
        report: None,
        list: false,
    };
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let mut value = |name: &str| {
            args.next()
                .cloned()
                .ok_or_else(|| format!("{name} needs a value"))
        };
        match arg.as_str() {
            "--profile" => options.profile = Some(value("--profile")?),
            "--all" => options.all = true,
            "--id" => options.id = Some(value("--id")?),
            "--suite" => options.suite = Some(value("--suite")?),
            "--headless" => options.headless = true,
            "--seed" => {
                let text = value("--seed")?;
                options.seed = text
                    .parse()
                    .map_err(|_| format!("--seed expects a number, got {text}"))?;
            }
            "--repeat" => {
                let text = value("--repeat")?;
                options.repeat = text
                    .parse()
                    .ok()
                    .filter(|n| (1..=100).contains(n))
                    .ok_or_else(|| format!("--repeat expects 1 to 100, got {text}"))?;
            }
            "--out" => options.out = PathBuf::from(value("--out")?),
            "--report" => options.report = Some(PathBuf::from(value("--report")?)),
            "--list" => options.list = true,
            "-h" | "--help" => return Err(String::new()),
            other => return Err(format!("unknown argument {other}")),
        }
    }
    if options.all && (options.profile.is_some() || options.id.is_some()) {
        return Err("--all cannot be combined with --profile or --id".into());
    }
    if !options.all && options.id.is_none() && options.profile.is_none() {
        options.profile = Some("core-3d".into());
    }
    Ok(options)
}

/// A test the run will report on.
struct Planned {
    id: String,
    suite: String,
    title: String,
    requirement: Option<Requirement>,
    required: bool,
    note: Option<String>,
    def: Option<TestDef>,
}

fn plan(options: &Options) -> Result<(Option<profile::Resolved>, Vec<Planned>), String> {
    let registered = |id: &str| suites::find(id).filter(|t| !t.control);
    let keep_suite = |suite: &str| options.suite.as_deref().is_none_or(|s| s == suite);
    if let Some(name) = &options.profile {
        let resolved = profile::load(&hect_dir().join("spec/profiles"), name)?;
        let planned: Vec<Planned> = resolved
            .entries
            .iter()
            .filter(|e| keep_suite(&e.suite))
            .filter(|e| options.id.as_deref().is_none_or(|id| id == e.id))
            .map(|e| Planned {
                id: e.id.clone(),
                suite: e.suite.clone(),
                title: e.title.clone(),
                requirement: Some(e.requirement),
                required: e.requirement == Requirement::Mandatory,
                note: e.note.clone(),
                def: registered(&e.id),
            })
            .collect();
        if let Some(id) = &options.id
            && planned.is_empty()
        {
            return Err(format!("{id} is not in profile {name}"));
        }
        return Ok((Some(resolved), planned));
    }
    let defs: Vec<TestDef> = if let Some(id) = &options.id {
        vec![suites::find(id).ok_or_else(|| format!("no test {id}"))?]
    } else {
        suites::registry()
            .into_iter()
            .filter(|t| !t.control)
            .collect()
    };
    let planned = defs
        .into_iter()
        .filter(|t| keep_suite(t.suite))
        .map(|t| Planned {
            id: t.id.into(),
            suite: t.suite.into(),
            title: t.title.into(),
            requirement: None,
            required: true,
            note: None,
            def: Some(t),
        })
        .collect();
    Ok((None, planned))
}

/// Runs one test in a child process and judges what it left.
fn run_once(
    test: &TestDef,
    options: &Options,
    run: u32,
) -> (Status, Option<String>, ChildResult, PathBuf) {
    let runs = options.out.join("runs");
    let logs = options.out.join("logs");
    let evidence = options.out.join("evidence");
    let result_path = runs.join(format!("{}-{run}.json", test.id));
    let log_path = logs.join(format!("{}-{run}.log", test.id));
    let empty = ChildResult {
        id: test.id.into(),
        outcome: Outcome::Error,
        message: None,
        assertions: Vec::new(),
        evidence: Vec::new(),
    };
    let error = |message: String| {
        (
            Status::Error,
            Some(message),
            empty.clone(),
            log_path.clone(),
        )
    };
    for dir in [&runs, &logs, &evidence] {
        if let Err(e) = std::fs::create_dir_all(dir) {
            return error(format!("{}: {e}", dir.display()));
        }
    }
    let _ = std::fs::remove_file(&result_path);
    let log = match std::fs::File::create(&log_path) {
        Ok(file) => file,
        Err(e) => return error(format!("{}: {e}", log_path.display())),
    };
    let log_err = match log.try_clone() {
        Ok(file) => file,
        Err(e) => return error(format!("{}: {e}", log_path.display())),
    };
    let exe = match std::env::current_exe() {
        Ok(exe) => exe,
        Err(e) => return error(format!("cannot find the hect binary: {e}")),
    };
    let mut command = Command::new(exe);
    command
        .args([
            "--child",
            test.id,
            "--seed",
            &options.seed.to_string(),
            "--result",
        ])
        .arg(&result_path)
        .arg("--evidence")
        .arg(&evidence)
        .env("HECT_DIR", hect_dir())
        .stdin(Stdio::null())
        .stdout(log)
        .stderr(log_err);
    if options.headless {
        command.arg("--headless");
    }
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(e) => return error(format!("cannot start the test process: {e}")),
    };
    let started = Instant::now();
    let timeout = Duration::from_secs(test.timeout_s);
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if started.elapsed() > timeout => {
                let _ = child.kill();
                let _ = child.wait();
                return error(format!(
                    "timed out after {} s; the process was killed",
                    test.timeout_s
                ));
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(20)),
            Err(e) => return error(format!("waiting for the test process: {e}")),
        }
    };
    let result: Option<ChildResult> = std::fs::read_to_string(&result_path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok());
    let Some(result) = result else {
        return error(format!(
            "the test process ended ({status}) without a readable result"
        ));
    };
    let (status, reason) = judge(test.id, status.success(), &status.to_string(), &result);
    (status, reason, result, log_path)
}

/// The verdict. Only a clean exit, a result for this test, at least one
/// assertion and no failed assertion give PASS.
fn judge(id: &str, clean_exit: bool, exit: &str, result: &ChildResult) -> (Status, Option<String>) {
    if !clean_exit {
        return (
            Status::Error,
            Some(format!("the test process ended with {exit}")),
        );
    }
    if result.id != id {
        return (
            Status::Error,
            Some(format!("the result is for {}, not {id}", result.id)),
        );
    }
    match result.outcome {
        Outcome::Error => return (Status::Error, result.message.clone()),
        Outcome::Blocked => return (Status::Blocked, result.message.clone()),
        Outcome::Ran => {}
    }
    if result.assertions.is_empty() {
        return (Status::Error, Some("no assertion was recorded".into()));
    }
    let failed = result.assertions.iter().filter(|a| !a.passed).count();
    if failed > 0 {
        let first = result
            .assertions
            .iter()
            .find(|a| !a.passed)
            .map_or(String::new(), |a| {
                format!(
                    ": {} (expected {}, observed {})",
                    a.name, a.expected, a.observed
                )
            });
        (
            Status::Fail,
            Some(format!(
                "{failed} of {} assertions failed{first}",
                result.assertions.len()
            )),
        )
    } else {
        (Status::Pass, None)
    }
}

fn execute(planned: &Planned, options: &Options) -> TestReport {
    let mut report = TestReport {
        id: planned.id.clone(),
        suite: planned.suite.clone(),
        title: planned.title.clone(),
        requirement: planned.requirement,
        required: planned.required,
        status: Status::Pass,
        reason: None,
        runs: 0,
        flaky: false,
        duration_ms: 0,
        assertions: Vec::new(),
        evidence: Vec::new(),
        log: None,
    };
    if planned.requirement == Some(Requirement::Excluded) {
        report.status = Status::NotApplicable;
        report.reason = planned.note.clone();
        return report;
    }
    let Some(test) = &planned.def else {
        report.status = Status::NotImplemented;
        report.reason = Some(
            planned
                .note
                .clone()
                .unwrap_or_else(|| "no executable test yet".into()),
        );
        return report;
    };
    let started = Instant::now();
    let mut statuses = Vec::new();
    for run in 1..=options.repeat {
        let (status, reason, result, log) = run_once(test, options, run);
        // The first run that is not a PASS gives its details.
        if statuses.is_empty() || (status != Status::Pass && report.status == Status::Pass) {
            report.reason = reason;
            report.assertions = result.assertions;
            report.evidence = result.evidence;
            report.log = Some(log.display().to_string());
        }
        report.status = report.status.worst(status);
        statuses.push(status);
    }
    report.runs = options.repeat;
    report.flaky = statuses.windows(2).any(|w| w[0] != w[1]);
    report.duration_ms = started.elapsed().as_millis();
    report
}

fn run(options: Options) -> ExitCode {
    let (resolved, planned) = match plan(&options) {
        Ok(plan) => plan,
        Err(message) => {
            eprintln!("hect: {message}");
            return ExitCode::from(2);
        }
    };
    if planned.is_empty() {
        eprintln!("hect: nothing selected");
        return ExitCode::from(2);
    }
    if options.list {
        for p in &planned {
            let state = if p.def.is_some() { "test" } else { "missing" };
            let requirement = p
                .requirement
                .map_or("required".to_owned(), |r| format!("{r:?}").to_lowercase());
            println!(
                "{:<16} {:<10} {:<9} {:<7} {}",
                p.id, p.suite, requirement, state, p.title
            );
        }
        return ExitCode::SUCCESS;
    }

    let started_at = SystemTime::now();
    let started = Instant::now();
    let mut tests = Vec::new();
    for p in &planned {
        let report = execute(p, &options);
        println!(
            "{:<15} {:<16} {}{}",
            report.status.label(),
            report.id,
            report.title,
            report
                .reason
                .as_ref()
                .map_or(String::new(), |r| format!("\n{:32}{r}", ""))
        );
        tests.push(report);
    }
    let summary = report::summarize(&tests);
    let all_required_pass = tests
        .iter()
        .filter(|t| t.required)
        .all(|t| t.status == Status::Pass);
    let exit_code = if all_required_pass { 0 } else { 1 };
    let qualification = match &resolved {
        Some(r) if r.profile.state != "frozen" => Qualification {
            qualified: false,
            reason: format!("profile {} {} is a draft", r.profile.id, r.profile.version),
        },
        Some(r) if options.suite.is_some() || options.id.is_some() => Qualification {
            qualified: false,
            reason: format!("only part of profile {} was run", r.profile.id),
        },
        Some(r) if all_required_pass => Qualification {
            qualified: true,
            reason: format!(
                "every mandatory test of {} {} passes",
                r.profile.id, r.profile.version
            ),
        },
        Some(r) => Qualification {
            qualified: false,
            reason: format!(
                "{} of {} mandatory tests of {} {} pass",
                summary.required_pass, summary.required, r.profile.id, r.profile.version
            ),
        },
        None => Qualification {
            qualified: false,
            reason: "no profile was run".into(),
        },
    };
    let report = Report {
        schema_version: report::REPORT_SCHEMA,
        hect_version: env!("CARGO_PKG_VERSION"),
        profile: resolved.as_ref().map(|r| ProfileRef {
            id: r.profile.id.clone(),
            version: r.profile.version.clone(),
            state: r.profile.state.clone(),
            chain: r.chain.iter().map(|(id, v)| format!("{id} {v}")).collect(),
        }),
        selection: Selection {
            profile: options.profile.clone(),
            suite: options.suite.clone(),
            id: options.id.clone(),
            all: options.all,
            headless: options.headless,
            repeat: options.repeat,
        },
        environment: report::environment(&repo_dir()),
        seed: options.seed,
        started_at: report::utc(started_at),
        duration_ms: started.elapsed().as_millis(),
        tests,
        summary,
        qualification,
        exit_code,
    };
    let path = options
        .report
        .clone()
        .unwrap_or_else(|| options.out.join("report.json"));
    if let Err(message) = report::write(&report, &path) {
        eprintln!("hect: the report was not written: {message}");
        return ExitCode::from(2);
    }
    let s = &report.summary;
    let percent = |r: Option<f64>| r.map_or("N/A".to_owned(), |r| format!("{:.0}%", r * 100.0));
    println!(
        "\n{} required: {} pass; conformance {}, execution coverage {}, pass rate of executed tests {}",
        s.required,
        s.required_pass,
        percent(s.conformance),
        percent(s.execution_coverage),
        percent(s.executed_pass_rate),
    );
    println!(
        "{}",
        s.counts
            .iter()
            .filter(|(_, n)| **n > 0)
            .map(|(label, n)| format!("{label} {n}"))
            .collect::<Vec<_>>()
            .join(", ")
    );
    println!("{}", report.qualification.reason);
    println!("report: {}", path.display());
    ExitCode::from(exit_code)
}

/// The test process: runs one test and writes its result file.
fn child(args: &[String]) -> ExitCode {
    let mut id = None;
    let mut seed = 42;
    let mut result_path = None;
    let mut evidence_dir = None;
    let mut headless = false;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--seed" => seed = args.next().and_then(|s| s.parse().ok()).unwrap_or(42),
            "--result" => result_path = args.next().map(PathBuf::from),
            "--evidence" => evidence_dir = args.next().map(PathBuf::from),
            "--headless" => headless = true,
            other if id.is_none() => id = Some(other.to_owned()),
            other => {
                eprintln!("hect child: unknown argument {other}");
                return ExitCode::from(3);
            }
        }
    }
    let (Some(id), Some(result_path), Some(evidence_dir)) = (id, result_path, evidence_dir) else {
        eprintln!("hect child: --child <ID> --result <file> --evidence <dir> are needed");
        return ExitCode::from(3);
    };
    let Some(test) = suites::find(&id) else {
        eprintln!("hect child: no test {id}");
        return ExitCode::from(3);
    };
    let mut ctx = Ctx {
        id: id.clone(),
        seed,
        hect_dir: hect_dir(),
        evidence_dir,
        headless,
        assertions: Vec::new(),
        evidence: Vec::new(),
    };
    // In the test's log: what ran, and with which seed.
    println!("HECT {} seed {}", ctx.id, ctx.seed);
    let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (test.run)(&mut ctx)));
    let (outcome, message) = match ran {
        Ok(Ok(())) => (Outcome::Ran, None),
        Ok(Err(Stop::Blocked(reason))) => (Outcome::Blocked, Some(reason)),
        Ok(Err(Stop::Error(reason))) => (Outcome::Error, Some(reason)),
        Err(panic) => {
            let text = panic
                .downcast_ref::<&str>()
                .map(|s| (*s).to_owned())
                .or_else(|| panic.downcast_ref::<String>().cloned())
                .unwrap_or_else(|| "unknown panic".into());
            (Outcome::Error, Some(format!("panicked: {text}")))
        }
    };
    let result = ChildResult {
        id,
        outcome,
        message,
        assertions: ctx.assertions,
        evidence: ctx.evidence,
    };
    let written = serde_json::to_string_pretty(&result)
        .map_err(|e| e.to_string())
        .and_then(|text| {
            let temporary = result_path.with_extension("json.tmp");
            std::fs::write(&temporary, text).map_err(|e| e.to_string())?;
            std::fs::rename(&temporary, &result_path).map_err(|e| e.to_string())
        });
    match written {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!(
                "hect child: cannot write {}: {message}",
                result_path.display()
            );
            ExitCode::from(3)
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("--child") {
        return child(&args[1..]);
    }
    match parse(&args) {
        Ok(options) => run(options),
        Err(message) => {
            if !message.is_empty() {
                eprintln!("hect: {message}\n");
            }
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use model::Assertion;

    fn result(outcome: Outcome, passed: &[bool]) -> ChildResult {
        ChildResult {
            id: "HECT-X-001".into(),
            outcome,
            message: Some("why".into()),
            assertions: passed
                .iter()
                .map(|&passed| Assertion {
                    name: "a".into(),
                    expected: "e".into(),
                    observed: "o".into(),
                    tolerance: None,
                    passed,
                })
                .collect(),
            evidence: Vec::new(),
        }
    }

    #[test]
    fn only_a_clean_complete_result_passes() {
        let id = "HECT-X-001";
        assert_eq!(
            judge(id, true, "0", &result(Outcome::Ran, &[true])).0,
            Status::Pass
        );
        assert_eq!(
            judge(id, true, "0", &result(Outcome::Ran, &[true, false])).0,
            Status::Fail
        );
        assert_eq!(
            judge(id, true, "0", &result(Outcome::Ran, &[])).0,
            Status::Error
        );
        assert_eq!(
            judge(id, false, "signal 6", &result(Outcome::Ran, &[true])).0,
            Status::Error
        );
        assert_eq!(
            judge(id, true, "0", &result(Outcome::Error, &[true])).0,
            Status::Error
        );
        assert_eq!(
            judge(id, true, "0", &result(Outcome::Blocked, &[])).0,
            Status::Blocked
        );
        assert_eq!(
            judge("HECT-Y-001", true, "0", &result(Outcome::Ran, &[true])).0,
            Status::Error
        );
    }

    #[test]
    fn a_repeat_never_hides_a_failure() {
        assert_eq!(Status::Pass.worst(Status::Fail), Status::Fail);
        assert_eq!(Status::Fail.worst(Status::Pass), Status::Fail);
        assert_eq!(Status::Fail.worst(Status::Error), Status::Error);
    }

    #[test]
    fn every_registered_id_is_unique() {
        let ids: Vec<&str> = suites::registry().iter().map(|t| t.id).collect();
        let mut unique = ids.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(ids.len(), unique.len());
    }
}
