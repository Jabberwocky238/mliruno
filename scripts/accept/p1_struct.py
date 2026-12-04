#!/usr/bin/env python3
"""SPEC phase 1: the file-system and source checks of P1-1, P1-2 and P1-13 (interface).

    python3 scripts/accept/p1_struct.py P1-1|P1-2|P1-13

Prints one line per failed rule and exits 1 when any rule fails.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CRATE = ROOT / "crates" / "mlirformat"
SRC = CRATE / "src"
DIALECTS = (
    "acc affine amdgpu arith arm_neon arm_sme arm_sve async bufferization builtin cf complex emitc func gpu "
    "index irdl linalg llvm math memref ml_program mpi nvgpu nvvm omp pdl pdl_interp ptr quant rocdl scf shape "
    "shard smt sparse_tensor spirv tensor tosa transform ub vcix vector wasmssa x86 xegpu xevm"
).split()
DOWNSTREAM = ["mlirbytecode", "mlirpass", "mlirllvm", "mlirtarget"]

fails: list[str] = []


def fail(msg: str):
    fails.append(msg)


def rs(path: Path):
    return sorted(p for p in path.rglob("*.rs") if "target" not in p.parts)


def text_files(path: Path):
    for p in sorted(path.rglob("*")):
        if p.is_file() and "target" not in p.parts and p.suffix in {".rs", ".py", ".sh", ".toml", ".md"}:
            yield p


def strip_tests(src: str) -> str:
    """`src` without its trailing `#[cfg(test)] mod tests { ... }`"""
    at = src.find("#[cfg(test)]")
    return src if at < 0 else src[:at]


def file_of(op: str) -> str:
    """The file an op is in: its name without the dialect, `.` → `_`, camel case → snake case"""
    rest = op.split(".", 1)[1]
    out = []
    for part in rest.split("."):
        s = re.sub(r"([a-z0-9])([A-Z])", r"\1_\2", part)
        s = re.sub(r"([A-Z]+)([A-Z][a-z])", r"\1_\2", s)
        out.append(s.lower())
    return "_".join(out) + ".rs"


def p1_1():
    gone = ["td", "tblgen", "src/cli", "src/verifier", "tests/generated", "examples", "sampleplugin", "BENCHMARK.md"]
    for g in gone:
        if (CRATE / g).exists():
            fail(f"crates/mlirformat/{g} exists")
    refs = re.compile(r"mlirformat/(td|tblgen|sampleplugin|examples|BENCHMARK\.md)\b|src/(cli|verifier)/|tests/generated")
    for p in text_files(ROOT / "crates"):
        if p.name in {"SPEC.md"} or "fixtures" in p.parts or "corpus" in p.parts:
            continue
        if refs.search(p.read_text(errors="replace")):
            fail(f"{p.relative_to(ROOT)} refers to a removed path")
    for p in CRATE.rglob("*.gen.rs"):
        if "target" not in p.parts:
            fail(f"{p.relative_to(ROOT)}: a .gen.rs file")
    d = SRC / "dialects"
    if d.exists():
        entries = {p.name for p in d.iterdir()}
        want = set(DIALECTS) | {"mod.rs"}
        for extra in sorted(entries - want):
            fail(f"src/dialects/{extra}: not one of the 47 dialect directories")
        for miss in sorted(want - entries):
            fail(f"src/dialects/{miss} missing")
        for ns in DIALECTS:
            dd = d / ns
            if not dd.is_dir():
                continue
            mod = dd / "mod.rs"
            if not mod.exists():
                fail(f"src/dialects/{ns}/mod.rs missing")
            else:
                body = strip_tests(mod.read_text())
                for bad in ["#[mlir::op", "\nfn ", "\npub fn ", "\nimpl", "\npub(crate) fn "]:
                    if bad in body:
                        fail(f"src/dialects/{ns}/mod.rs: `{bad.strip()}` outside its tests")
                if "#[cfg(test)]" not in mod.read_text():
                    fail(f"src/dialects/{ns}/mod.rs: no dialect tests")
            for f in sorted(dd.glob("*.rs")):
                if f.name == "mod.rs":
                    continue
                src = f.read_text()
                if f.name.startswith("_"):
                    if "#[mlir::op" in src:
                        fail(f"src/dialects/{ns}/{f.name}: #[mlir::op] in a non-op file")
                    continue
                ops = strip_tests(src).count("#[mlir::op")
                if ops != 1:
                    fail(f"src/dialects/{ns}/{f.name}: defines {ops} ops by hand, not 1")
                if "#[cfg(test)]" not in src:
                    fail(f"src/dialects/{ns}/{f.name}: no op tests")
    else:
        fail("src/dialects missing")
    for old in sorted(d.glob("*_ops.rs")) + sorted(d.glob("*_types.rs")) if d.exists() else []:
        fail(f"{old.relative_to(ROOT)}: an old dialect file")
    for p in rs(SRC):
        # no macro_rules! wraps the proc macro: every op is written out by hand
        for m in re.finditer(r"macro_rules!\s*(\w+)\s*\{", p.read_text()):
            from_ = m.end() - 1
            body = p.read_text()[from_:]
            depth = 0
            for k, ch in enumerate(body):
                depth += ch == "{"
                depth -= ch == "}"
                if depth == 0:
                    break
            if "#[mlir::op" in body[:k]:
                fail(f"{p.relative_to(ROOT)}: macro_rules! {m.group(1)} wraps #[mlir::op]")
        if re.search(r"\b(glsl|nir)\b", p.stem):
            fail(f"{p.relative_to(ROOT)}: glsl/nir in mlirformat")
    top_rs = {p.name for p in SRC.glob("*.rs")}
    if top_rs != {"lib.rs", "ir.rs", "op.rs", "parse.rs", "print.rs"}:
        fail(f"src/*.rs is {sorted(top_rs)}, not lib/ir/op/parse/print")
    top_dirs = {p.name for p in SRC.iterdir() if p.is_dir()}
    if top_dirs != {"values", "dialects"}:
        fail(f"src/*/ is {sorted(top_dirs)}, not values/dialects")
    lib = SRC / "lib.rs"
    if lib.exists():
        t = lib.read_text()
        if re.search(r"^\s*pub mod ", t, re.M):
            fail("src/lib.rs: pub mod")
        if "macro_rules!" in t:
            fail("src/lib.rs: macro_rules!")
    mods = {p.stem for p in SRC.glob("*.rs")} | {p.name for p in SRC.iterdir() if p.is_dir()}
    mods -= {"lib"}
    path_use = re.compile(r"\bmlirformat::(" + "|".join(sorted(mods | {"affine_expr", "numbering", "syntax", "interfaces", "traits", "verifier"})) + r")::")
    for c in DOWNSTREAM:
        for p in rs(ROOT / "crates" / c):
            if path_use.search(p.read_text(errors="replace")):
                fail(f"{p.relative_to(ROOT)}: mlirformat::<module>:: path")
    for p in rs(CRATE / "tests") + rs(ROOT / "src") + rs(ROOT / "tests"):
        if path_use.search(p.read_text(errors="replace")):
            fail(f"{p.relative_to(ROOT)}: mlirformat::<module>:: path")
    for p in list(text_files(CRATE)):
        if "fixtures" in p.parts:
            continue
        t = p.read_text(errors="replace")
        # upstream op names (`test.tblgen_constant`) are not the tool
        bare = re.sub(r"\btest\.tblgen_\w+", "", t)
        for word in ["tblgen", "dump-json", "#[path ="]:
            if word in bare:
                fail(f"{p.relative_to(ROOT)}: `{word}`")
    toml = (CRATE / "Cargo.toml").read_text()
    if "[[bin]]" in toml:
        fail("crates/mlirformat/Cargo.toml: [[bin]]")
    for dep in ["clap", "serde_json", "tikv-jemallocator"]:
        if re.search(rf"^{dep}\s*=", toml, re.M):
            fail(f"crates/mlirformat/Cargo.toml: depends on {dep}")


def p1_2():
    for p in rs(SRC) + rs(CRATE / "macros"):
        t = p.read_text()
        for bad in [r"\benum Trait\b", r"\bstruct OpInfo\b", r"\bstruct OpInfos\b", r"\bOpInfos\b", r"of_op\(", r'format!\("\{\}\.yield"', r'"\{ns\}\.yield"']:
            if re.search(bad, t):
                fail(f"{p.relative_to(ROOT)}: `{bad}`")
    for c in DOWNSTREAM:
        for p in rs(ROOT / "crates" / c):
            if re.search(r"\bOpInfos?\b", p.read_text(errors="replace")):
                fail(f"{p.relative_to(ROOT)}: OpInfo(s)")
    if not (CRATE / "tests" / "ui").is_dir():
        fail("crates/mlirformat/tests/ui: no compile-fail tests of the macro's consistency checks")


def p1_13():
    for p in rs(SRC):
        t = p.read_text()
        for bad in ["ThreadSingle", "ThreadMulti", "thread_local", "std::thread"]:
            if bad in t:
                fail(f"{p.relative_to(ROOT)}: `{bad}`")
        for m in re.finditer(r"pub fn (\w+_in)\b", t):
            if re.match(r"(parse|print|show|read|write)", m.group(1)):
                fail(f"{p.relative_to(ROOT)}: pub fn {m.group(1)}")


def main():
    which = sys.argv[1]
    {"P1-1": p1_1, "P1-2": p1_2, "P1-13": p1_13}[which]()
    for f in fails:
        print(f"  {f}")
    print(f"{which} structure: {len(fails)} failed rules")
    sys.exit(1 if fails else 0)


if __name__ == "__main__":
    main()
