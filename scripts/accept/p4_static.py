#!/usr/bin/env python3
"""SPEC phase 4's acceptance checks that read the source (no build): P4-1 structure and
dependencies, P4-2 no dynamic dispatch or reflection, P4-5 each interface impl in its dialect's
dispatch list and the reverse. Prints one line a check (`ok` / `FAIL` and why); exits 1 on a FAIL.

    python3 scripts/accept/p4_static.py
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CRATES = ROOT / "crates"
fails = 0


def report(name: str, problems: list[str]) -> None:
    global fails
    if problems:
        fails += 1
        print(f"FAIL {name}: {len(problems)}")
        for p in problems[:15]:
            print(f"     {p}")
    else:
        print(f"ok   {name}")


def rust_files(*dirs: Path):
    for d in dirs:
        if d.is_dir():
            yield from sorted(d.rglob("*.rs"))


def code_lines(path: Path):
    """(line number, text) of `path` without line comments"""
    for i, l in enumerate(path.read_text(errors="replace").splitlines(), 1):
        if l.lstrip().startswith("//"):
            continue
        yield i, l


def rel(p: Path) -> str:
    return str(p.relative_to(ROOT))


# ---- P4-1 ----
members = (ROOT / "Cargo.toml").read_text()
report("P4-1 mlircontext is a workspace member", [] if '"crates/mlircontext"' in members else ["not in [workspace] members"])

ctx_toml = (CRATES / "mlircontext" / "Cargo.toml").read_text()
report("P4-1 mlircontext depends on none of mlirformat/mlirpass/mlirtarget/mlirllvm",
       [d for d in ("mlirformat", "mlirpass", "mlirtarget", "mlirllvm") if re.search(rf"^{d}\s*=", ctx_toml, re.M)])

problems = []
for c in ("mlirformat", "mlirpass", "mlirtarget"):
    t = (CRATES / c / "Cargo.toml").read_text()
    m = re.search(r"^mlircontext\s*=\s*(.*)$", t, re.M)
    if not m:
        problems.append(f"{c}: no mlircontext dependency")
    elif "path" in m.group(1) or "workspace" in m.group(1) or not re.search(r'version\s*=\s*"=', m.group(1)):
        problems.append(f"{c}: mlircontext {m.group(1).strip()}")
report("P4-1 mlircontext by its exact published version", problems)

BANNED = {
    "mlirformat": ["MlirOpt", "Template", "Module", "Ir", "Index", "DenseOp", "DenseValue", "DenseBlock", "DenseRegion", "OpInterface", "Want", "Implementations"],
    "mlirpass": ["Body", "Ctx", "BodyCx", "Interfaces"],
    "mlirtarget": ["Host"],
}
problems = []
for c, names in BANNED.items():
    src = CRATES / c / "src"
    for f in rust_files(src):
        if "/legacy/" in str(f):
            continue
        for i, l in code_lines(f):
            for n in names:
                if re.search(rf"\b(struct|enum|trait|type)\s+{n}\b", l):
                    problems.append(f"{rel(f)}:{i}: {n}")
report("P4-1 the removed types are gone (mlirpass src/legacy aside, not built)", problems)

problems = []
for c in ("mlircontext", "mlirformat", "mlirpass", "mlirtarget"):
    for f in rust_files(CRATES / c / "src"):
        if "/legacy/" in str(f):
            continue
        dialect_layer = c == "mlirformat" and f.parent.name == "dialects" and f.name == "mod.rs"
        for i, l in code_lines(f):
            if re.match(r"\s*pub(\([^)]*\))?\s+mod\s", l) and not dialect_layer:
                problems.append(f"{rel(f)}:{i}: {l.strip()}")
report("P4-1 no pub mod (mlirformat's dialect layer aside)", problems)

problems = []
for c in ("mlircontext", "mlirformat", "mlirpass"):
    for f in rust_files(CRATES / c / "src"):
        if "/legacy/" in str(f):
            continue
        for i, l in code_lines(f):
            if re.match(r"\s*(pub(\([^)]*\))?\s+)?static\s+(mut\s+)?[A-Z_][A-Z0-9_]*\s*:", l):
                problems.append(f"{rel(f)}:{i}: {l.strip()[:80]}")
            if "implement!" in l:
                problems.append(f"{rel(f)}:{i}: implement!")
report("P4-1 no global variables, no implement!", problems)

problems = []
if (CRATES / "mlircontext" / "macros").exists():
    problems.append("crates/mlircontext/macros exists")
lib = (CRATES / "mlirformat" / "macros" / "src" / "lib.rs").read_text()
for m in ("op", "dialect", "registry"):
    if not (CRATES / "mlirformat" / "macros" / "src" / f"{m}.rs").exists():
        problems.append(f"mlirformat-macros: no {m}.rs")
    if not re.search(rf"pub fn {m}\s*\(", lib):
        problems.append(f"mlirformat-macros lib.rs: no entry `{m}`")
report("P4-1 the macros in mlirformat-macros, a file each; mlircontext has none", problems)

# ---- P4-2 ----
PATTERN = re.compile(r"dyn\s+Op\b|\bTypeId\b|core::any|std::any|downcast|\bdlopen\b|as_interface")
for c in ("mlircontext", "mlirformat", "mlirpass", "mlirtarget"):
    problems, legacy = [], 0
    for f in rust_files(CRATES / c / "src"):
        for i, l in code_lines(f):
            if PATTERN.search(l):
                if "/legacy/" in str(f):
                    legacy += 1
                else:
                    problems.append(f"{rel(f)}:{i}: {l.strip()[:90]}")
    if legacy:
        problems.append(f"(and {legacy} in src/legacy, not built: to go with the port)")
    report(f"P4-2 {c}: no dyn Op / TypeId / any / downcast / as_interface / dlopen", problems)
root_src = ROOT / "src"
report("P4-2 the root package's src", [f"{rel(f)}:{i}" for f in rust_files(root_src) for i, l in code_lines(f) if PATTERN.search(l)])

# ---- P4-5 ----
interface_list = (CRATES / "mlirformat" / "macros" / "src" / "interface_list.rs").read_text()
INTERFACES = re.findall(r'"([A-Za-z]+)"', re.search(r"INTERFACES: &\[&str\] = &\[(.*?)\];", interface_list, re.S).group(1))
problems = []
dialects = CRATES / "mlirformat" / "src" / "dialects"
for d in sorted(p for p in dialects.iterdir() if (p / "mod.rs").is_file()):
    mod = (d / "mod.rs").read_text()
    listed: set[tuple[str, str]] = set()
    m = re.search(r"interfaces\s*=\s*\[(.*?)\n    \]", mod, re.S)
    if m:
        for iface, ops in re.findall(r"(\w+)\(\s*([^)]*)\)", m.group(1)):
            for op in re.findall(r"\w+", ops):
                listed.add((iface, op))
    implemented: set[tuple[str, str]] = set()
    for f in sorted(d.glob("*.rs")):
        for iface, op in re.findall(r"impl<'a>\s+(?:crate::)?(\w+)<'a>\s+for\s+(\w+)<'a>", f.read_text()):
            if iface in INTERFACES:
                implemented.add((iface, op))
    for iface, op in sorted(implemented - listed):
        problems.append(f"{d.name}: impl {iface} for {op}, not in its interfaces list")
    for iface, op in sorted(listed - implemented):
        problems.append(f"{d.name}: {iface}({op}) listed, no impl found")
report("P4-5 each interface impl in its dialect's dispatch list, and the reverse", problems)

pass_kinds = ("Builder", "Patterns", "TypeConverter", "ConversionTarget", "Rewriter")
problems = []
for f in rust_files(CRATES / "mlirformat" / "src" / "interfaces"):
    for i, l in code_lines(f):
        if re.search(r"fn \w+[^;{]*&mut\s+(SSA|mlircontext::SSA)\b", l) or any(re.search(rf"\b{k}\b", l) for k in pass_kinds):
            problems.append(f"{rel(f)}:{i}: {l.strip()[:90]}")
report("P4-5 mlirformat's interfaces read the IR only (pass processes are mlirpass's)", problems)

sys.exit(1 if fails else 0)
