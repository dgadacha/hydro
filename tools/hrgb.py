#!/usr/bin/env python3
"""Hydro Reference Game Benchmark (HRGB) tooling.

The JSON files of docs/hrgb are the source of truth; the Markdown views are
generated from them. Hydro statuses are checked against real test logs: a
status the logs do not support is reported, never shown as a result.

  python3 tools/hrgb.py collect   test logs in artifacts/hrgb and HECT reports in
                                  artifacts/hect -> docs/hrgb/runs/<date>.json
  python3 tools/hrgb.py check     validate everything; exit code 1 on a problem
  python3 tools/hrgb.py render    write the Markdown views of docs/hrgb

Inputs (docs/hrgb): doom3-capabilities.json, doom3-modules.json,
hydro-matrix.json, primitives.json, roadmap.json, runs/*.json.
The Doom 3 reference clone is read from $HRGB_DOOM3, by default
~/Documents/hydro-references/DOOM-3; without it, sources are not verified
and the check says so.
"""

from __future__ import annotations

import datetime as _dt
import json
import os
import platform
import re
import subprocess
import sys
from collections import Counter, defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HRGB = ROOT / "docs" / "hrgb"
LOGS = ROOT / "artifacts" / "hrgb"
HECT_REPORTS = ROOT / "artifacts" / "hect"
HECT_PROFILES = ROOT / "hect" / "spec" / "profiles"
DOOM3 = Path(os.environ.get("HRGB_DOOM3", Path.home() / "Documents/hydro-references/DOOM-3"))

DOOM3_URL = "https://github.com/id-Software/DOOM-3"
DOOM3_COMMIT = "a9c49da5afb18201d31e3f0a429a037e56ce2b9a"

ID_RE = re.compile(r"^D3-[A-Z]+-\d{2}[a-z]?$")
KINDS = {"generic", "composed", "content", "historical"}
CONFIRMATIONS = ["CONFIRMED_CODE", "PARTIAL_CODE", "UNKNOWN", "NOT_IN_DOOM3"]
ORIGINS = {"initial", "corrected", "added"}
MODULE_STATUSES = {"analyzed", "out_of_scope", "blocked"}
STATUSES = ["PASS", "PARTIAL", "FAIL", "NOT_IMPLEMENTED", "BLOCKED", "UNKNOWN", "N/A"]
AXES = ["R", "S", "N", "E", "T"]
AXIS_NAMES = {"R": "runtime", "S": "Studio", "N": "no-code", "E": "export", "T": "HECT"}
# What a PASS must rest on, per axis: an API test does not prove Studio.
PASS_NEEDS = {"R": {"cargo", "selftest"}, "S": {"selftest"}, "N": {"selftest"}, "E": {"selftest"}, "T": {"hect"}}
DOMAIN_ORDER = ["CORE", "SCRIPT", "REND", "LEVEL", "PHYS", "PLAY", "AI", "ANIM", "AUDIO", "UI", "GAME", "NET", "TOOL", "STUDIO"]


def load(name: str):
    with open(HRGB / name, encoding="utf-8") as handle:
        return json.load(handle)


def domain_of(cap_id: str) -> str:
    return cap_id.split("-")[1]


def sort_key(cap_id: str):
    domain = domain_of(cap_id)
    rank = DOMAIN_ORDER.index(domain) if domain in DOMAIN_ORDER else len(DOMAIN_ORDER)
    number = cap_id.split("-")[2]
    return (rank, int(number[:2]), number[2:])


# ---------------------------------------------------------------- collect


def parse_cargo(text: str):
    passed, failed, crate = [], [], "?"
    for line in text.splitlines():
        found = re.search(r"Running (?:unittests )?\S+ \(target/.*/([a-z0-9_]+)-[0-9a-f]+\)", line)
        if found:
            crate = found.group(1)
            continue
        found = re.match(r"test (\S+) \.\.\. (ok|FAILED|ignored)", line)
        if found:
            name = f"{crate}::{found.group(1)}"
            (passed if found.group(2) == "ok" else failed).append(name)
    return passed, failed


def parse_swift(text: str):
    passed, failed = [], []
    for found in re.finditer(r"Test Case '-\[\w+\.(\w+) (\w+)\]' (passed|failed)", text):
        name = f"{found.group(1)}.{found.group(2)}"
        (passed if found.group(3) == "passed" else failed).append(name)
    return sorted(set(passed)), sorted(set(failed))


def git(*args: str) -> str:
    return subprocess.run(["git", *args], cwd=ROOT, capture_output=True, text=True).stdout.strip()


def collect() -> int:
    run = {
        "schemaVersion": 1,
        "date": _dt.date.today().isoformat(),
        "hydroCommit": git("rev-parse", "--short", "HEAD"),
        "uncommittedChanges": bool(git("status", "--porcelain")),
        "machine": {
            "os": f"macOS {platform.mac_ver()[0]}" if platform.system() == "Darwin" else platform.platform(),
            "arch": platform.machine(),
            "cpu": subprocess.run(["sysctl", "-n", "machdep.cpu.brand_string"], capture_output=True, text=True).stdout.strip(),
        },
    }
    cargo = LOGS / "cargo-test.log"
    if cargo.exists():
        passed, failed = parse_cargo(cargo.read_text())
        run["cargo"] = {"command": "cargo test --workspace", "passed": passed, "failed": failed}
    swift = LOGS / "swift-test.log"
    if swift.exists():
        passed, failed = parse_swift(swift.read_text())
        run["swift"] = {"command": "scripts/build-studio.sh test", "passed": passed, "failed": failed}
    selftest = LOGS / "studio-selftest.json"
    if selftest.exists():
        report = json.loads(selftest.read_text())
        checks = report.get("checks", [])
        run["selftest"] = {
            "command": '"dist/Hydro Studio.app/Contents/MacOS/HydroStudio" --project examples/basic-scene --self-test <report>',
            "passed": [c["name"] for c in checks if c.get("passed")],
            "failed": [c["name"] for c in checks if not c.get("passed")],
            "notes": report.get("notes", []),
        }
    # HECT: every report*.json of artifacts/hect. A test that fails or errs in
    # any report counts as failed; NOT_IMPLEMENTED and BLOCKED are neither.
    reports = sorted(HECT_REPORTS.glob("report*.json"))
    if reports:
        passed, failed, profiles = set(), set(), []
        for path in reports:
            report = json.loads(path.read_text())
            profile = report.get("profile") or {}
            profiles.append(f"{profile.get('id', 'no profile')} {profile.get('version', '')}".strip())
            for test in report.get("tests", []):
                if test["status"] == "PASS":
                    passed.add(test["id"])
                elif test["status"] in ("FAIL", "ERROR"):
                    failed.add(test["id"])
        run["hect"] = {
            "command": "target/debug/hect --profile <profile> [--report <file>]",
            "profiles": profiles,
            "passed": sorted(passed - failed),
            "failed": sorted(failed),
        }
    out = HRGB / "runs" / f"{run['date']}.json"
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(run, indent=1, ensure_ascii=False) + "\n")
    for key in ("cargo", "swift", "selftest", "hect"):
        if key in run:
            print(f"{key}: {len(run[key]['passed'])} passed, {len(run[key]['failed'])} failed")
        else:
            print(f"{key}: no log")
    print(f"wrote {out.relative_to(ROOT)}")
    return 0


# ---------------------------------------------------------------- checks


class Problems(list):
    def add(self, message: str) -> None:
        self.append(message)


def latest_run():
    runs = sorted((HRGB / "runs").glob("*.json"))
    return (json.loads(runs[-1].read_text()), runs[-1].name) if runs else (None, None)


def verify_source(source: dict, cache: dict) -> str | None:
    """None when the reference is real, else what is wrong."""
    path = DOOM3 / source.get("path", "")
    if not path.is_file():
        return f"no file {source.get('path')}"
    if path not in cache:
        cache[path] = path.read_text(encoding="latin-1").split("\n")
    lines = cache[path]
    found = re.match(r"^\s*L?(\d+)(?:\s*-\s*L?(\d+))?\s*$", str(source.get("lines", "")))
    if not found:
        return f"unreadable line range {source.get('lines')!r} in {source.get('path')}"
    start = int(found.group(1))
    end = int(found.group(2) or start)
    if not (1 <= start <= end <= len(lines)):
        return f"lines {start}-{end} outside {source.get('path')} ({len(lines)} lines)"
    words = re.findall(r"[A-Za-z_][A-Za-z0-9_]*", source.get("symbol", ""))
    if not words:
        return None
    window = "\n".join(lines[max(0, start - 4) : min(len(lines), end + 3)])
    # A symbol may be a phrase ("reloadGuis / listGuis commands"): one of its
    # code-like words (with a capital, an underscore or a digit) must be there.
    code_words = [w for w in words if re.search(r"[A-Z_0-9]", w[1:]) or "_" in w] or words[-1:]
    if not any(w in window for w in code_words):
        return f"{source.get('symbol')} not found near {source.get('path')}:{start}-{end}"
    return None


def check_capabilities(caps, modules, problems: Problems, stats: dict) -> None:
    ids = Counter(c.get("id") for c in caps)
    for cap_id, count in ids.items():
        if count > 1:
            problems.add(f"duplicate capability id {cap_id}")
        if not ID_RE.match(str(cap_id)):
            problems.add(f"malformed capability id {cap_id!r}")
    known = set(ids)
    required = ["id", "domain", "title", "description", "sources", "behavior", "dependencies", "kind",
                "confirmation", "origin", "scenario", "expected", "negative"]
    cache: dict = {}
    checked = verified = 0
    doom3_available = (DOOM3 / "neo").is_dir()
    for cap in caps:
        for key in required:
            if key not in cap:
                problems.add(f"{cap.get('id')}: missing {key}")
        if cap.get("kind") not in KINDS:
            problems.add(f"{cap.get('id')}: kind {cap.get('kind')!r}")
        if cap.get("confirmation") not in CONFIRMATIONS:
            problems.add(f"{cap.get('id')}: confirmation {cap.get('confirmation')!r}")
        if cap.get("origin") not in ORIGINS:
            problems.add(f"{cap.get('id')}: origin {cap.get('origin')!r}")
        if cap.get("origin") == "corrected" and not cap.get("correction"):
            problems.add(f"{cap.get('id')}: corrected without saying what")
        for dep in cap.get("dependencies", []):
            if dep not in known and not dep.startswith("D3-STUDIO-"):
                problems.add(f"{cap.get('id')}: depends on unknown {dep}")
        if cap.get("confirmation") in ("CONFIRMED_CODE", "PARTIAL_CODE") and not cap.get("sources"):
            problems.add(f"{cap.get('id')}: confirmed in code without a source")
        if doom3_available:
            for source in cap.get("sources", []):
                checked += 1
                wrong = verify_source(source, cache)
                if wrong:
                    problems.add(f"{cap.get('id')}: source {wrong}")
                else:
                    verified += 1
    stats["sources_checked"] = checked
    stats["sources_verified"] = verified
    stats["doom3_available"] = doom3_available
    for module in modules:
        if module.get("status") not in MODULE_STATUSES:
            problems.add(f"module {module.get('module')}: status {module.get('status')!r}")
        if module.get("status") != "analyzed" and not module.get("reason"):
            problems.add(f"module {module.get('module')}: {module.get('status')} without a reason")


def evidence_state(ref: str, run) -> str:
    """ok, failed, missing (not in the run) or code (a pointer, not a proof)."""
    kind, _, name = ref.partition(":")
    if kind == "code":
        path = name.rsplit(":", 1)[0]
        return "code" if (ROOT / path).exists() else "missing"
    if run is None or kind not in run:
        return "missing"
    if name in run[kind]["passed"]:
        return "ok"
    if name in run[kind]["failed"]:
        return "failed"
    return "missing"


def effective(axis: str, cell: dict, run) -> tuple[str, list[str]]:
    status = cell.get("status", "UNKNOWN")
    notes = []
    refs = cell.get("evidence", [])
    states = {ref: evidence_state(ref, run) for ref in refs}
    for ref, state in states.items():
        if state in ("failed", "missing"):
            notes.append(f"{ref} {state}")
    if status == "PASS":
        proof = [r for r in refs if r.partition(":")[0] in PASS_NEEDS[axis] and states[r] == "ok"]
        if any(states[r] == "failed" for r in refs):
            return "FAIL", notes
        if not proof:
            return "UNKNOWN", notes + [f"PASS on {AXIS_NAMES[axis]} needs a passing {'/'.join(sorted(PASS_NEEDS[axis]))} test"]
    if status == "N/A" and not cell.get("note"):
        notes.append("N/A without a justification")
    return status, notes


def check_matrix(matrix, caps, primitives, roadmap, run, problems: Problems) -> dict:
    cap_ids = {c["id"] for c in caps}
    rows = {row["id"]: row for row in matrix["rows"]}
    prim_ids = {p["id"] for p in primitives}
    lot_ids = {lot["id"] for lot in roadmap["lots"]}
    for cap_id in cap_ids | {r for r in rows if r.startswith("D3-STUDIO-")}:
        if cap_id not in rows:
            problems.add(f"matrix: no row for {cap_id}")
    for row_id, row in rows.items():
        if row_id not in cap_ids and not row_id.startswith("D3-STUDIO-"):
            problems.add(f"matrix: row {row_id} is not a capability")
        all_pass = True
        for axis in AXES:
            cell = row.get(axis)
            if not isinstance(cell, dict) or cell.get("status") not in STATUSES:
                problems.add(f"matrix {row_id}: {axis} missing or bad status")
                all_pass = False
                continue
            status, notes = effective(axis, cell, run)
            if status != cell["status"]:
                problems.add(f"matrix {row_id} {axis}: declared {cell['status']}, evidence says {status} ({'; '.join(notes)})")
            elif notes and not (status == "FAIL" and all(n.endswith(" failed") for n in notes)):
                problems.add(f"matrix {row_id} {axis}: {'; '.join(notes)}")
            if status not in ("PASS", "N/A"):
                all_pass = False
        if not all_pass:
            if not row.get("primitives"):
                problems.add(f"matrix {row_id}: a gap without a primitive")
            if not row.get("acceptance"):
                problems.add(f"matrix {row_id}: a gap without an acceptance criterion")
        for prim in row.get("primitives", []):
            if prim not in prim_ids:
                problems.add(f"matrix {row_id}: unknown primitive {prim}")
        if row.get("lot") and row["lot"] not in lot_ids:
            problems.add(f"matrix {row_id}: unknown lot {row['lot']}")
    for prim in primitives:
        if prim.get("lot") not in lot_ids:
            problems.add(f"primitive {prim['id']}: unknown lot {prim.get('lot')}")
        for dep in prim.get("depends_on", []):
            if dep not in prim_ids:
                problems.add(f"primitive {prim['id']}: depends on unknown {dep}")
        if len(prim.get("uses_outside_reference", [])) < 2:
            problems.add(f"primitive {prim['id']}: needs two uses outside the reference game")
    return rows


HECT_ID_RE = re.compile(r"^HECT-[A-Z]+(-[A-Z]+)?-\d{3}$")


def hect_titles() -> dict:
    """The title of every test a HECT profile lists, by ID."""
    titles = {}
    for path in sorted(HECT_PROFILES.glob("*.json")):
        with open(path, encoding="utf-8") as handle:
            for entry in json.load(handle).get("tests", []):
                titles[entry["id"]] = entry["title"]
    return titles


def check_hect_ids(rows, primitives, problems: Problems) -> None:
    """A planned HECT ID names one test. An ID a HECT profile already uses
    keeps that test's meaning: a primitive cites it with the profile's title,
    and a matrix row plans it only as T evidence or through a primitive of
    the row that cites it."""
    titles = hect_titles()
    planned = {}
    for prim in primitives:
        for entry in prim.get("hect", []):
            test_id, _, text = entry.partition(" ")
            if not HECT_ID_RE.match(test_id):
                problems.add(f"primitive {prim['id']}: bad HECT ID {test_id}")
                continue
            if test_id in titles and text != titles[test_id]:
                problems.add(f"primitive {prim['id']}: {test_id} is \"{titles[test_id]}\" in a HECT profile, planned here as \"{text}\"")
            if planned.setdefault(test_id, text) != text:
                problems.add(f"primitive {prim['id']}: {test_id} planned twice with different meanings")
    cited = {prim["id"]: {e.partition(" ")[0] for e in prim.get("hect", [])} for prim in primitives}
    for row_id, row in rows.items():
        evidence = {e[len("hect:"):] for e in row.get("T", {}).get("evidence", []) if e.startswith("hect:")}
        by_primitive = set().union(*(cited.get(p, set()) for p in row.get("primitives", [])))
        for test_id in row.get("hect", []):
            if not HECT_ID_RE.match(test_id):
                problems.add(f"matrix {row_id}: bad HECT ID {test_id}")
            elif test_id in titles and test_id not in evidence and test_id not in by_primitive:
                problems.add(f"matrix {row_id}: plans {test_id}, which is \"{titles[test_id]}\" in a HECT profile")
        for test_id in sorted(evidence - set(row.get("hect", []))):
            problems.add(f"matrix {row_id}: T evidence {test_id} missing from its planned HECT list")


def order_lots(roadmap, primitives, problems: Problems) -> list[str]:
    lots = {lot["id"]: lot for lot in roadmap["lots"]}
    for lot in lots.values():
        for dep in lot.get("depends_on", []):
            if dep not in lots:
                problems.add(f"lot {lot['id']}: depends on unknown {dep}")
    # A lot needs the lots of the primitives its primitives depend on.
    prim_lot = {p["id"]: p.get("lot") for p in primitives}
    for prim in primitives:
        for dep in prim.get("depends_on", []):
            mine, theirs = prim.get("lot"), prim_lot.get(dep)
            if mine and theirs and mine != theirs and theirs not in closure(lots, mine):
                problems.add(f"primitive {prim['id']} ({mine}) depends on {dep} ({theirs}) but {mine} does not come after {theirs}")
    order, state = [], {}

    def visit(lot_id, path):
        if state.get(lot_id) == "done":
            return
        if state.get(lot_id) == "open":
            problems.add("cycle between lots: " + " -> ".join(path + [lot_id]))
            return
        state[lot_id] = "open"
        for dep in lots[lot_id].get("depends_on", []):
            if dep in lots:
                visit(dep, path + [lot_id])
        state[lot_id] = "done"
        order.append(lot_id)

    for lot_id in lots:
        visit(lot_id, [])
    return order


def closure(lots, lot_id, seen=None):
    seen = set() if seen is None else seen
    for dep in lots.get(lot_id, {}).get("depends_on", []):
        if dep not in seen:
            seen.add(dep)
            closure(lots, dep, seen)
    return seen


def coverage(rows, run):
    table = {}
    for axis in AXES:
        counts = Counter(effective(axis, row[axis], run)[0] for row in rows.values() if isinstance(row.get(axis), dict))
        applicable = sum(n for status, n in counts.items() if status != "N/A")
        table[axis] = (counts, applicable)
    return table


def run_checks(verbose=True):
    problems, stats = Problems(), {}
    caps = load("doom3-capabilities.json")["capabilities"]
    modules = load("doom3-modules.json")["modules"]
    matrix = load("hydro-matrix.json")
    primitives = load("primitives.json")["primitives"]
    roadmap = load("roadmap.json")
    run, run_name = latest_run()
    if run is None:
        problems.add("no evidence run in docs/hrgb/runs: run `collect` after the tests")
    check_capabilities(caps, modules, problems, stats)
    if not stats["doom3_available"]:
        problems.add(f"Doom 3 clone not found at {DOOM3}: sources not verified")
    rows = check_matrix(matrix, caps, primitives, roadmap, run, problems)
    check_hect_ids(rows, primitives, problems)
    order = order_lots(roadmap, primitives, problems)
    if verbose:
        print(f"capabilities: {len(caps)}; sources verified {stats['sources_verified']}/{stats['sources_checked']}")
        print(f"matrix rows: {len(rows)}; evidence run: {run_name}")
        print("lot order: " + " -> ".join(order))
        for axis, (counts, applicable) in coverage(rows, run).items():
            print(f"  {AXIS_NAMES[axis]:8} PASS {counts.get('PASS', 0)}/{applicable}  " + ", ".join(f"{s} {counts[s]}" for s in STATUSES if counts.get(s)))
        for problem in problems:
            print("PROBLEM " + problem)
        print(f"{len(problems)} problem(s)")
    return problems, dict(caps=caps, modules=modules, matrix=matrix, primitives=primitives, roadmap=roadmap,
                          run=run, run_name=run_name, rows=rows, order=order, stats=stats)


# ---------------------------------------------------------------- render


def cell(text) -> str:
    return str(text).replace("|", "\\|").replace("\n", " ")


def fmt_sources(sources) -> str:
    return "; ".join(f"`{s['path']}` {s.get('symbol', '')} ({s.get('lines', '')})" for s in sources) or "—"


def render_doom3(data) -> str:
    caps = sorted(data["caps"], key=lambda c: sort_key(c["id"]))
    stats = data["stats"]
    by_domain = defaultdict(list)
    for cap in caps:
        by_domain[domain_of(cap["id"])].append(cap)
    out = [
        "# HRGB — Doom 3 (2004): functional reference inventory",
        "",
        "Generated by `tools/hrgb.py render` from `doom3-capabilities.json` and `doom3-modules.json`. Do not edit by hand.",
        "The French brief this inventory answers is kept in `docs/specs/HRGB_DOOM3.md`.",
        "",
        "## Reference",
        "",
        f"- Repository: {DOOM3_URL}, commit `{DOOM3_COMMIT}` (2012-01-31, the GPL release of 2011-11-22). Not BFG Edition.",
        "- Clone: outside the Hydro repository, read-only, never a build dependency (`~/Documents/hydro-references/DOOM-3`, cloned 2026-12-03).",
        "- Licence: GPL-3 with id Software additional terms (`COPYING.txt`, file headers). Used as documentation only: no code, shader, script or data is copied or translated into Hydro.",
        "- Scope: the C++ source (`neo/`) and `base/default.cfg`. The game data (scripts, entity defs, materials, sound shaders, GUIs, maps, models) is not in the repository: behavior that lives there is marked UNKNOWN.",
        "- Method: code reading by subsystem, with path, symbol and line of every source; no execution of the game (no game data). Original Resurrection of Evil code (`neo/d3xp`) is listed as a delta.",
        f"- Source check: {stats['sources_verified']} of {stats['sources_checked']} references verified by `tools/hrgb.py check` (file exists, lines in range, symbol present near the lines).",
        "",
        "## Counts",
        "",
        "| Domain | Rows | " + " | ".join(CONFIRMATIONS) + " | initial | corrected | added |",
        "|---|---|" + "---|" * (len(CONFIRMATIONS) + 3),
    ]
    for domain in sorted(by_domain, key=lambda d: DOMAIN_ORDER.index(d) if d in DOMAIN_ORDER else 99):
        rows = by_domain[domain]
        conf = Counter(c["confirmation"] for c in rows)
        orig = Counter(c["origin"] for c in rows)
        out.append(f"| {domain} | {len(rows)} | " + " | ".join(str(conf.get(k, 0)) for k in CONFIRMATIONS)
                   + f" | {orig.get('initial', 0)} | {orig.get('corrected', 0)} | {orig.get('added', 0)} |")
    total_conf = Counter(c["confirmation"] for c in caps)
    total_orig = Counter(c["origin"] for c in caps)
    out.append(f"| **All** | **{len(caps)}** | " + " | ".join(str(total_conf.get(k, 0)) for k in CONFIRMATIONS)
               + f" | {total_orig.get('initial', 0)} | {total_orig.get('corrected', 0)} | {total_orig.get('added', 0)} |")
    out += ["", "Kinds: " + ", ".join(f"{k} {n}" for k, n in sorted(Counter(c['kind'] for c in caps).items())) + ".", ""]
    out += ["## Modules of the repository", "", "| Module | Files | Status | Reason |", "|---|---|---|---|"]
    for module in data["modules"]:
        out.append(f"| {cell(module['module'])} | {cell(module.get('files', ''))} | {module['status']} | {cell(module.get('reason', ''))} |")
    corrected = [c for c in caps if c["origin"] == "corrected" or c["confirmation"] == "NOT_IN_DOOM3"]
    if corrected:
        out += ["", "## Corrections to the initial inventory", "", "| ID | Correction |", "|---|---|"]
        for cap in corrected:
            out.append(f"| {cap['id']} | {cell(cap.get('correction') or cap['description'])} |")
    for domain in sorted(by_domain, key=lambda d: DOMAIN_ORDER.index(d) if d in DOMAIN_ORDER else 99):
        out += ["", f"## {domain}", "", "| ID | Capability | Kind | Confirmation | Origin |", "|---|---|---|---|---|"]
        for cap in by_domain[domain]:
            out.append(f"| {cap['id']} | {cell(cap['title'])} | {cap['kind']} | {cap['confirmation']} | {cap['origin']} |")
        for cap in by_domain[domain]:
            out += [
                "",
                f"### {cap['id']} — {cap['title']}",
                "",
                f"- Observable: {cap['description']}",
                f"- Behavior: {cap['behavior']}",
            ]
            if cap.get("data_driven"):
                out.append(f"- Data-driven: {cap['data_driven']}")
            out.append(f"- Sources: {fmt_sources(cap.get('sources', []))}")
            if cap.get("dependencies"):
                out.append(f"- Depends on: {', '.join(cap['dependencies'])}")
            out.append(f"- Validation: {cap['scenario']} Expected: {cap['expected']} Negative: {cap['negative']}")
    out += ["", "## Integrated scenarios (from the brief)", ""]
    out += [f"{i}. {s}" for i, s in enumerate(data["roadmap"].get("scenarios", []), 1)]
    return "\n".join(out) + "\n"


def render_matrix(data) -> str:
    rows = data["rows"]
    caps = {c["id"]: c for c in data["caps"]}
    run = data["run"]
    lots = {lot["id"]: lot for lot in data["roadmap"]["lots"]}
    prims = {p["id"]: p for p in data["primitives"]}
    out = [
        "# Hydro capability matrix (Doom 3 reference)",
        "",
        "Generated by `tools/hrgb.py render` from `hydro-matrix.json`. Do not edit by hand. The French brief is kept in `docs/specs/HYDRO_CAPABILITY_MATRIX.md`.",
        "",
        "## How to read it",
        "",
        "- R runtime, S Studio, N no-code, E export, T HECT. Statuses: PASS, PARTIAL, FAIL, NOT_IMPLEMENTED, BLOCKED, UNKNOWN, N/A.",
        "- A PASS is shown only when the evidence run below holds a passing test of the right kind: a runtime test (cargo) or the Studio self-test for R; the Studio self-test, which drives the real window, for S, N and E. Swift API tests and code pointers support a PARTIAL, never a PASS. T rests on a HECT report (`hect:<test ID>`); a HECT test that covers part of a row's acceptance gives a PARTIAL.",
        "- `tools/hrgb.py check` recomputes every status from the evidence and fails when a declared status is not supported.",
    ]
    if run:
        out += [
            "",
            "## Evidence run",
            "",
            f"- Date {run['date']}, Hydro commit `{run['hydroCommit']}`" + (" with uncommitted changes" if run.get("uncommittedChanges") else "") + ".",
            f"- Machine: {run['machine'].get('os')}, {run['machine'].get('arch')}, {run['machine'].get('cpu')}.",
        ]
        for key, label in (("cargo", "Rust tests"), ("swift", "Swift tests"), ("selftest", "Studio self-test"), ("hect", "HECT")):
            if key in run:
                out.append(f"- {label} (`{run[key]['command']}`): {len(run[key]['passed'])} passed, {len(run[key]['failed'])} failed" + (": " + "; ".join(run[key]['failed']) if run[key]['failed'] else "") + ".")
            else:
                out.append(f"- {label}: not run.")
    out += ["", "## Coverage", "", "Denominator: every row of the axis except N/A. UNKNOWN, PARTIAL, FAIL and BLOCKED stay in it.", "",
            "| Axis | PASS | " + " | ".join(s for s in STATUSES if s != "PASS") + " | Coverage |", "|---|---|" + "---|" * len(STATUSES)]
    for axis, (counts, applicable) in coverage(rows, run).items():
        share = f"{counts.get('PASS', 0)}/{applicable}" if applicable else "N/A"
        out.append(f"| {AXIS_NAMES[axis]} | {counts.get('PASS', 0)} | " + " | ".join(str(counts.get(s, 0)) for s in STATUSES if s != "PASS") + f" | {share} |")
    out += ["", "No HRGB level is attributed: level L1 needs every mandatory primitive of the scope to pass its runtime tests, and no T cell is a PASS yet.", ""]
    out += ["## Matrix", "", "| ID | Capability | R | S | N | E | T | Priority | Lot |", "|---|---|---|---|---|---|---|---|---|"]
    for row_id in sorted(rows, key=sort_key):
        row = rows[row_id]
        title = caps.get(row_id, {}).get("title") or row.get("title", "")
        statuses = [effective(axis, row[axis], run)[0] for axis in AXES]
        out.append(f"| {row_id} | {cell(title)} | " + " | ".join(statuses) + f" | {row.get('priority', '')} | {row.get('lot', '')} |")
    out += ["", "## Evidence and gaps"]
    for row_id in sorted(rows, key=sort_key):
        row = rows[row_id]
        title = caps.get(row_id, {}).get("title") or row.get("title", "")
        out += ["", f"### {row_id} — {title}", ""]
        for axis in AXES:
            c = row[axis]
            status = effective(axis, c, run)[0]
            refs = ", ".join(f"`{r}`" for r in c.get("evidence", []))
            line = f"- {AXIS_NAMES[axis]}: **{status}**"
            if c.get("note"):
                line += f". {c['note']}"
            if refs:
                line += f" Evidence: {refs}."
            out.append(line)
        if row.get("gap"):
            out.append(f"- Gap: {row['gap']}")
        if row.get("primitives"):
            out.append("- Primitives: " + ", ".join(f"{p} ({prims[p]['title']})" if p in prims else p for p in row["primitives"]))
        if row.get("studio"):
            out.append(f"- Studio path: {row['studio']}")
        if row.get("mode"):
            out.append(f"- Mode: {row['mode']}")
        if row.get("acceptance"):
            out.append(f"- Acceptance: {row['acceptance']}")
        if row.get("hect"):
            out.append(f"- Planned HECT: {', '.join(row['hect'])}")
        if row.get("lot") in lots:
            out.append(f"- Lot: {row['lot']} — {lots[row['lot']]['title']}")
    return "\n".join(out) + "\n"


def render_roadmap_section(data) -> str:
    lots = {lot["id"]: lot for lot in data["roadmap"]["lots"]}
    prims_by_lot = defaultdict(list)
    for prim in data["primitives"]:
        prims_by_lot[prim["lot"]].append(prim)
    rows_by_lot = defaultdict(list)
    for row_id, row in data["rows"].items():
        if row.get("lot"):
            rows_by_lot[row["lot"]].append(row_id)
    out = ["| Order | Lot | Depends on | Primitives | Capabilities served |", "|---|---|---|---|---|"]
    for i, lot_id in enumerate(data["order"], 1):
        lot = lots[lot_id]
        prims = ", ".join(p["id"] for p in prims_by_lot.get(lot_id, [])) or "—"
        served = len(rows_by_lot.get(lot_id, []))
        out.append(f"| {i} | {lot_id} — {cell(lot['title'])} | {', '.join(lot.get('depends_on', [])) or '—'} | {prims} | {served} |")
    out += ["", "| Primitive | Lot | Depends on | Two uses outside Doom 3 |", "|---|---|---|---|"]
    for lot_id in data["order"]:
        for prim in prims_by_lot.get(lot_id, []):
            uses = "; ".join(prim.get("uses_outside_reference", []))
            out.append(f"| {prim['id']} — {cell(prim['title'])} | {lot_id} | {', '.join(prim.get('depends_on', [])) or '—'} | {cell(uses)} |")
    return "\n".join(out)


def render() -> int:
    problems, data = run_checks(verbose=False)
    (HRGB / "HRGB_DOOM3.md").write_text(render_doom3(data), encoding="utf-8")
    (HRGB / "HYDRO_CAPABILITY_MATRIX.md").write_text(render_matrix(data), encoding="utf-8")
    roadmap_md = HRGB / "ROADMAP.md"
    if roadmap_md.exists():
        text = roadmap_md.read_text(encoding="utf-8")
        start, end = "<!-- generated: lots -->", "<!-- end generated -->"
        if start in text and end in text:
            head, rest = text.split(start, 1)
            _, tail = rest.split(end, 1)
            roadmap_md.write_text(head + start + "\n" + render_roadmap_section(data) + "\n" + end + tail, encoding="utf-8")
    print("wrote docs/hrgb/HRGB_DOOM3.md, docs/hrgb/HYDRO_CAPABILITY_MATRIX.md and the lots of docs/hrgb/ROADMAP.md")
    if problems:
        print(f"{len(problems)} problem(s): run `check` to list them")
    return 0


def main(argv) -> int:
    command = argv[1] if len(argv) > 1 else "check"
    if command == "collect":
        return collect()
    if command == "check":
        problems, _ = run_checks()
        return 1 if problems else 0
    if command == "render":
        return render()
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv))
