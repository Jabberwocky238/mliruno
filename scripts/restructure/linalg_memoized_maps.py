#!/usr/bin/env python3
"""The indexing maps MLIR 23.1.5 memoizes on a linalg named op (`linalg.memoized_indexing_maps`, set
by its `getIndexingMaps` when the verifier asks), read from the generated
LinalgNamedStructuredOps.yamlgen.cpp.inc: each op's maps as written, and what each symbol is bound
to (the k-th value of `strides` / `dilations`, or itself).

    python3 scripts/restructure/linalg_memoized_maps.py [--check] [<llvm build dir>]

Writes crates/mlirformat/src/dialects/linalg/_maps.rs (the table) and has each such op's `Parse`
call `n.memoize(Self::spec().name)` after `Named::parse`. `--check`: exit 1 unless both are so.
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
LINALG = ROOT / "crates" / "mlirformat" / "src" / "dialects" / "linalg"
args = [a for a in sys.argv[1:] if not a.startswith("--")]
BUILD = Path(args[0]) if args else Path.home() / "llvm-project" / "build-mlir"
GEN = BUILD / "tools/mlir/include/mlir/Dialect/Linalg/IR"
CHECK = "--check" in sys.argv


def table():
    td = (GEN / "LinalgNamedStructuredOps.yamlgen.td").read_text()
    names = dict(re.findall(r'^def (\w+) : LinalgStructuredBase_Op<"([\w.]+)"', td, re.M))
    inc = (GEN / "LinalgNamedStructuredOps.yamlgen.cpp.inc").read_text()
    binds = {}
    for cls, body in re.findall(r"static SmallVector<AffineExpr> getSymbolBindings\((\w+) self\) \{(.*?)\n\}", inc, re.S):
        out = []
        for m in re.finditer(r"getAffineSymbolExpr\((\d+), context\)|self\.get(\w+)\(\)\.getValues<int64_t>\(\)\[(\d+)\]", body):
            if m.group(1) is not None:
                out.append(None)
            else:
                attr = re.sub(r"(?<!^)([A-Z])", r"_\1", m.group(2)).lower()
                out.append((attr, int(m.group(3))))
        binds[cls] = out
    rows = []
    for cls, body in re.findall(r"ArrayAttr (\w+)::getIndexingMaps\(\) \{(.*?)\n\}", inc, re.S):
        if "memoizeAttr" not in body:
            continue
        maps = re.findall(r'parseAttribute\("affine_map<(.*?)>", context\)', body)
        rows.append(("linalg." + names[cls], maps, binds.get(cls, [])))
    return sorted(rows)


def render(rows):
    out = ["//! The indexing maps MLIR memoizes on a linalg named op (`linalg.memoized_indexing_maps`, set by",
           "//! its `getIndexingMaps` when the verifier asks): written by",
           "//! scripts/restructure/linalg_memoized_maps.py from LinalgNamedStructuredOps.yamlgen.cpp.inc",
           "",
           "/// Each op: its maps as MLIR's yaml writes them, and each symbol's binding (the value at an index",
           "/// of `strides` or `dilations`, or the symbol itself)",
           "pub(super) const MEMOIZED: &[(&str, &[&str], &[Option<(&str, usize)>])] = &["]
    for name, maps, binds in rows:
        ms = ", ".join(f'"{m}"' for m in maps)
        bs = ", ".join("None" if b is None else f'Some(("{b[0]}", {b[1]}))' for b in binds)
        out.append(f'    ("{name}", &[{ms}], &[{bs}]),')
    out.append("];")
    return "\n".join(out) + "\n"


def main():
    rows = table()
    bad = 0
    want = render(rows)
    path = LINALG / "_maps.rs"
    if not path.exists() or path.read_text() != want:
        if CHECK:
            print(f"{path.relative_to(ROOT)}: stale")
            bad += 1
        else:
            path.write_text(want)
    mod = LINALG / "mod.rs"
    src = mod.read_text()
    if "mod _maps;" not in src:
        if CHECK:
            print("linalg/mod.rs: no `mod _maps;`")
            bad += 1
        else:
            src, n = re.subn(r"^(mod _types;\n)", r"\1mod _maps;\n", src, count=1, flags=re.M)
            assert n == 1, "mod _types; not found"
            mod.write_text(src)
    call = "let mut n = Named::parse(p)?;\n"
    done = 0
    for name, _, _ in rows:
        files = [f for f in LINALG.glob("*.rs") if f'#[mlir::op("{name}"' in f.read_text()]
        if len(files) != 1:
            print(f"{name}: {len(files)} files define it")
            bad += 1
            continue
        f = files[0]
        s = f.read_text()
        if "n.memoize(Self::spec().name);" in s:
            continue
        if CHECK or s.count(call) != 1:
            print(f"{f.name}: no memoize call")
            bad += 1
            continue
        indent = re.search(r"^( *)" + re.escape(call), s, re.M).group(1)
        s = s.replace(call, call + f"{indent}n.memoize(Self::spec().name);\n")
        f.write_text(s)
        done += 1
    print(f"linalg_memoized_maps: {len(rows)} ops, {done} edited, {bad} problems")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
