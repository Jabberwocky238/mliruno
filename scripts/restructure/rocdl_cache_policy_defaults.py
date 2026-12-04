#!/usr/bin/env python3
"""SPEC phase 1: an op's declaration says what MLIR's does. The cache policies of the rocdl ops
(`aux`, `cpol`, `cachePolicy`, each `ROCDL_DefaultCachePolicyAttr<..>`: a `DefaultValuedAttr`
of `0 : i32`) are left out of no op MLIR reads, which writes `0 : i32` for one not given: the
field of each says its default, `#[attr(int = "i32", default = "0")]` (its `name = ".."` kept).
Which ops and arguments: llvm-project 23.1.5's `ROCDLOps.td`, read with
`llvm-tblgen --dump-json`.

    python3 scripts/restructure/rocdl_cache_policy_defaults.py --llvm ~/llvm-project [--tblgen PATH]
    python3 scripts/restructure/rocdl_cache_policy_defaults.py --check <before>   (P1-3, replay.py)
"""
import argparse
import json
import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
ROCDL = ROOT / "crates/mlirformat/src/dialects/rocdl"
DEFAULT = "getI32IntegerAttr(0)"


def defaulted(llvm, binary):
    """op name -> the arguments of it whose default is `0 : i32`"""
    inc = os.path.join(llvm, "mlir/include")
    td = os.path.join(inc, "mlir/Dialect/LLVMIR/ROCDLOps.td")
    recs = json.loads(subprocess.run([binary, "-I", inc, "--dump-json", td], capture_output=True, text=True, check=True).stdout)
    out = {}
    for r in recs.values():
        if not isinstance(r, dict) or "Op" not in r.get("!superclasses", []):
            continue
        for a, name in (r.get("arguments") or {}).get("args", []):
            d = recs.get(a.get("def")) if isinstance(a, dict) else None
            if isinstance(d, dict) and "DefaultValuedAttr" in d.get("!superclasses", []) and DEFAULT in str(d.get("defaultValue")):
                out.setdefault("rocdl." + r["opName"], []).append(name)
    return out


def snake(name):
    return re.sub(r"([a-z0-9])([A-Z])", r"\1_\2", name).lower()


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--llvm", default=os.path.expanduser("~/llvm-project"))
    ap.add_argument("--tblgen", default=None)
    opts = ap.parse_args()
    binary = opts.tblgen or os.path.join(opts.llvm, "build-mlir/bin/llvm-tblgen")
    want = defaulted(opts.llvm, binary)
    n, missing = 0, []
    for f in sorted(ROCDL.glob("*.rs")):
        if f.name.startswith("_") or f.name == "mod.rs":
            continue
        t = f.read_text()
        m = re.search(r'#\[mlir::op\(\s*"([^"]+)"', t)
        if not m or m[1] not in want:
            continue
        for arg in want[m[1]]:
            field = snake(arg)
            named = re.compile(rf'(\n    )#\[attr\(name = "{arg}"\)\]\n(    pub {field}: Option<Attribute<\'a>>,)')
            bare = re.compile(rf"(\n)(    pub {field}: Option<Attribute<'a>>,)")
            if named.search(t):
                t = named.sub(rf'\1#[attr(name = "{arg}", int = "i32", default = "0")]\n\2', t, count=1)
            elif arg == field and bare.search(t):
                t = bare.sub(r'\1    #[attr(int = "i32", default = "0")]\n\2', t, count=1)
            else:
                missing.append(f"{m[1]}.{arg}")
                continue
            n += 1
        f.write_text(t)
    for x in missing:
        print(f"rocdl_cache_policy_defaults: no field for {x}")
    print(f"rocdl_cache_policy_defaults: {n} fields")


if __name__ == "__main__":
    if "--check" in sys.argv:  # P1-3: rerun on <before> in memory, compare with the move commit (replay.py)
        sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
        from replay import check as _check
        sys.exit(_check(__file__, sys.argv))
    main()
