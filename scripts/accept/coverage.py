#!/usr/bin/env python3
"""SPEC phase 1, P1-10 / P1-11: the unit tests of the ops and the dialects, and the lines they run.

    python3 scripts/accept/coverage.py op         every op file: its tests, 100% of its lines
    python3 scripts/accept/coverage.py dialect    every dialect's mod.rs: its tests cover the dialect;
                                                  its `_types.rs` / `_syntax.rs`: 100% of their lines

Line coverage: `cargo test -p mlirformat --lib` built with `-C instrument-coverage` (in
target/cov), merged with `llvm-profdata` and read with `llvm-cov export -format=lcov` from the
rustup component `llvm-tools`. A file's lines are those `llvm-cov` counts outside its trailing
`#[cfg(test)] mod tests`.

Prints one line per failed rule and a final count line; exits 1 if any rule fails.
"""

import json
import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CRATE = ROOT / "crates" / "mlirformat"
DIALECTS = CRATE / "src" / "dialects"
COV = ROOT / "target" / "cov"
CASE = re.compile(r"\b(accept|reject_parse|reject_verify)\s+(\w+)\s*\{")

sys.path.insert(0, str(Path(__file__).resolve().parent))
import unit_ref  # noqa: E402  (the reader of `mlir_cases!`)

fails: list[str] = []


def fail(msg: str):
    fails.append(msg)


def tests_at(src: str) -> int:
    """The index where a file's trailing `#[cfg(test)]` starts (its length when it has none)"""
    at = src.find("#[cfg(test)]")
    return len(src) if at < 0 else at


def cases(path: Path):
    src = path.read_text()
    try:
        return list(unit_ref.cases_in(src[tests_at(src):]))
    except unit_ref.Bad as e:
        fail(f"{path.relative_to(ROOT)}: {e}")
        return []


def tool(name: str) -> str:
    sysroot = subprocess.run(["rustc", "--print", "sysroot"], capture_output=True, text=True, check=True).stdout.strip()
    host = re.search(r"host: (\S+)", subprocess.run(["rustc", "-vV"], capture_output=True, text=True, check=True).stdout).group(1)
    p = Path(sysroot) / "lib" / "rustlib" / host / "bin" / name
    if not p.exists():
        sys.exit(f"{p} missing: rustup component add llvm-tools")
    return str(p)


def line_coverage() -> dict[Path, dict[int, int]]:
    """Each source file's counted lines: line → times run"""
    for f in COV.glob("*.profraw"):
        f.unlink()
    COV.mkdir(parents=True, exist_ok=True)
    env = dict(os.environ, RUSTFLAGS="-C instrument-coverage", LLVM_PROFILE_FILE=str(COV / "%p-%m.profraw"), CARGO_TARGET_DIR=str(COV / "build"))
    build = subprocess.run(["cargo", "test", "-p", "mlirformat", "--lib", "--no-run", "--message-format=json"], cwd=ROOT, env=env, capture_output=True, text=True)
    bins = [m["executable"] for m in map(json.loads, filter(None, build.stdout.splitlines())) if m.get("reason") == "compiler-artifact" and m.get("executable")]
    if build.returncode or not bins:
        sys.exit(f"the instrumented build failed:\n{build.stderr[-3000:]}")
    subprocess.run(["cargo", "test", "-p", "mlirformat", "--lib"], cwd=ROOT, env=env, capture_output=True)
    data = COV / "merged.profdata"
    subprocess.run([tool("llvm-profdata"), "merge", "-sparse", *map(str, COV.glob("*.profraw")), "-o", str(data)], check=True)
    lcov = subprocess.run([tool("llvm-cov"), "export", "-format=lcov", f"-instr-profile={data}", *sum((["-object", b] for b in bins), [])], capture_output=True, text=True, check=True).stdout
    out: dict[Path, dict[int, int]] = {}
    cur: dict[int, int] | None = None
    for l in lcov.splitlines():
        if l.startswith("SF:"):
            cur = out.setdefault(Path(l[3:]).resolve(), {})
        elif l.startswith("DA:") and cur is not None:
            n, c = l[3:].split(",")[:2]
            cur[int(n)] = max(cur.get(int(n), 0), int(c))
    return out


def uncovered(cov: dict[Path, dict[int, int]], path: Path) -> list[int]:
    src = path.read_text()
    last = src.count("\n", 0, tests_at(src)) + 1
    lines = cov.get(path.resolve(), {})
    return sorted(n for n, c in lines.items() if c == 0 and n < last)


def op_files():
    for d in sorted(p for p in DIALECTS.iterdir() if p.is_dir()):
        for f in sorted(d.glob("*.rs")):
            if f.name != "mod.rs" and not f.name.startswith("_"):
                yield d.name, f


def check_lines(cov, files, what):
    for f in files:
        miss = uncovered(cov, f)
        if miss:
            shown = ", ".join(map(str, miss[:12])) + (" …" if len(miss) > 12 else "")
            fail(f"{f.relative_to(ROOT)}: {len(miss)} {what} lines never run ({shown})")


def p1_10(cov):
    files = []
    for _, f in op_files():
        files.append(f)
        if "#[cfg(test)]" not in f.read_text():
            fail(f"{f.relative_to(ROOT)}: no #[cfg(test)] mod tests")
        elif not cases(f):
            fail(f"{f.relative_to(ROOT)}: no mlir_cases! case")
    check_lines(cov, files, "op")
    return len(files)


def p1_11(cov):
    shared = []
    n = 0
    for d in sorted(p for p in DIALECTS.iterdir() if p.is_dir()):
        n += 1
        mod = d / "mod.rs"
        if not mod.exists() or "#[cfg(test)]" not in mod.read_text():
            fail(f"{d.relative_to(ROOT)}/mod.rs: no dialect tests")
            continue
        accepted = [c[2]["input"] for c in cases(mod) if c[0] == "accept"]
        text = "\n".join(accepted)
        # every op of the dialect, by its op file's `#[mlir::op("ns.name" ..)]`
        for f in sorted(d.glob("*.rs")):
            if f.name == "mod.rs" or f.name.startswith("_"):
                continue
            m = re.search(r'#\[mlir::op\(\s*"([\w.]+)"', f.read_text())
            if m and not re.search(rf'(?<![\w.]){re.escape(m.group(1))}(?![\w])|(?<![\w.]){re.escape(m.group(1).split(".", 1)[1])}\b', text):
                fail(f"{d.relative_to(ROOT)}/mod.rs: no case has {m.group(1)}")
        # every type and attribute of `_types.rs`, by its mnemonic
        types = d / "_types.rs"
        if types.exists():
            for mn in sorted(set(re.findall(r'mnemonic\s*=\s*"(\w+)"', types.read_text()))):
                if not re.search(rf"[!#]{d.name}\.{mn}\b|[!#]{mn}\b", text):
                    fail(f"{d.relative_to(ROOT)}/mod.rs: no case has the type or attribute `{mn}`")
        if accepted and not any(re.search(r"\{[^{}]*\{", t) for t in accepted):
            fail(f"{d.relative_to(ROOT)}/mod.rs: no case with a nested region")
        if accepted and not any(len(re.findall(r"^\s*\^\w+", t, re.M)) >= 1 for t in accepted):
            fail(f"{d.relative_to(ROOT)}/mod.rs: no case with several blocks")
        if accepted and not any(re.search(r"^[#!][\w.$-]+\s*=", t, re.M) for t in accepted):
            fail(f"{d.relative_to(ROOT)}/mod.rs: no case with an alias")
        shared += [p for p in (d / "_types.rs", d / "_syntax.rs") if p.exists()]
    check_lines(cov, shared, "shared")
    return n


def main():
    which = sys.argv[1] if len(sys.argv) > 1 else ""
    if which not in ("op", "dialect"):
        sys.exit(__doc__)
    if not DIALECTS.exists():
        sys.exit(f"{DIALECTS} missing")
    cov = line_coverage()
    n = p1_10(cov) if which == "op" else p1_11(cov)
    for f in fails:
        print(f"  {f}")
    label = "P1-10 op files" if which == "op" else "P1-11 dialects"
    print(f"{label}: {n}, failed rules {len(fails)}")
    sys.exit(1 if fails else 0)


if __name__ == "__main__":
    main()
