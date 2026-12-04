#!/usr/bin/env python3
"""Gives each multi-result op's result fields the ODS names MLIR 23.1.5 prints its result groups
with where it has no `getAsmResultNames` of its own: mlir-tblgen then writes one naming each
group after its ODS result (`%sum, %overflow = arith.addui_extended ..`, `%token, %bodyResults =
async.execute ..`). The printer names a multi-result op's groups by its fields' names (`Field::name`)
unless the op has `asm_name` / `asm_names`; this script puts `name = "<ods>"` on a result's
`#[dtype(..)]` where the field's identifier is not the ODS name, and lists the multi-result ops whose
MLIR op has its own `OpAsmOpInterface` without names (they need `asm_names`).

    python3 scripts/restructure/ods_result_names.py [--check] [<llvm build dir>]

The truth is read from the build's generated `*.cpp.inc` (`ExecuteOp::getAsmResultNames`) and
`*.h.inc` (`getOperationName`), under tools/mlir/include of the build (default
~/llvm-project/build-mlir).
"""

import re
import sys
from pathlib import Path

DIALECTS = Path(__file__).resolve().parents[2] / "crates" / "mlirformat" / "src" / "dialects"
args = [a for a in sys.argv[1:] if not a.startswith("--")]
BUILD = Path(args[0] if args else Path.home() / "llvm-project" / "build-mlir") / "tools" / "mlir" / "include"
CHECK = "--check" in sys.argv


def truth():
    """op name → the ODS names of its result groups, for the ops mlir-tblgen names"""
    out = {}
    for cpp in BUILD.rglob("*.cpp.inc"):
        src = cpp.read_text(errors="replace")
        gen = {}
        for m in re.finditer(r"void (\w+)::getAsmResultNames\(::mlir::OpAsmSetValueNameFn setNameFn\) \{\n((?:  auto resultGroup\d+ = getODSResults\(\d+\);\n  if \(!resultGroup\d+\.empty\(\)\)\n    setNameFn\(\*resultGroup\d+\.begin\(\), \"\w*\"\);\n)+)\}", src):
            gen[m.group(1)] = re.findall(r'"(\w*)"\);', m.group(2))
        if not gen:
            continue
        h = cpp.with_name(cpp.name.replace(".cpp.inc", ".h.inc"))
        if not h.exists():
            continue
        hsrc = h.read_text(errors="replace")
        for cls, names in gen.items():
            m = re.search(rf"class {cls} : public ::mlir::Op<{cls}\b.*?getOperationName\(\) \{{\s*return ::llvm::StringLiteral\(\"([\w.]+)\"\)", hsrc, re.S)
            if m:
                out[m.group(1)] = names
    return out


def main():
    named = truth()
    if not named:
        sys.exit(f"no generated getAsmResultNames under {BUILD}")
    bad = 0
    edits = 0
    for f in sorted(DIALECTS.glob("*/*.rs")):
        src = f.read_text()
        m = re.search(r'#\[mlir::op\("([\w.]+)"[^\n]*?\bresults\(([\w, ]+)\)', src)
        if not m:
            continue
        op, results = m.group(1), [r.strip() for r in m.group(2).split(",")]
        if len(results) < 2:
            continue
        own = re.search(r'#\[mlir::op\("[\w.]+",[^\n]*\basm_names?\s*=', src) is not None
        if op not in named:
            if not own:
                print(f"{f.relative_to(DIALECTS)}: {op} has several results and its own OpAsmOpInterface: give it asm_names")
                bad += 1
            continue
        want = named[op]
        if len(want) != len(results):
            print(f"{f.relative_to(DIALECTS)}: {op} results {results}, ODS {want}")
            bad += 1
            continue
        for field, ods in zip(results, want):
            fm = re.search(rf"((?:    #\[[^\n]*\]\n)*)    pub {field}: ", src)
            if not fm:
                print(f"{f.relative_to(DIALECTS)}: no field {field}")
                bad += 1
                continue
            attrs = fm.group(1)
            nm = re.search(r'#\[dtype\([^\n]*\bname = "(\w+)"', attrs)
            have = nm.group(1) if nm else field
            if have == ods:
                continue
            if CHECK:
                print(f"{f.relative_to(DIALECTS)}: {op} result {field} is `{ods}` in ODS")
                bad += 1
                continue
            if nm:
                new_attrs = attrs.replace(f'name = "{have}"', f'name = "{ods}"', 1)
            elif "#[dtype(" in attrs:
                new_attrs = re.sub(r"#\[dtype\(", f'#[dtype(name = "{ods}", ', attrs, count=1)
            else:
                new_attrs = attrs + f'    #[dtype(name = "{ods}")]\n'
            src = src[:fm.start()] + new_attrs + src[fm.start() + len(attrs):]
            edits += 1
        f.write_text(src)
    print(f"ods_result_names: {len(named)} ops named by mlir-tblgen, {edits} fields renamed, {bad} problems")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
