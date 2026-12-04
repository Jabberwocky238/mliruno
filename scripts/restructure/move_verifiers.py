#!/usr/bin/env python3
"""SPEC phase 1: a dialect's verification rules in its own directory. `src/verifier/<d>.rs` ->
`src/dialects/<d>/_verify.rs` (`<d>::Rules`), registered by `MlirOpt::upstream` with the dialect
(behind its feature); the verifier keeps `builtin`'s rules and a plugin's, no list of dialects.

    python3 scripts/restructure/move_verifiers.py
"""
import re
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "crates/mlirformat/src"
MOVE = {"acc": "Acc", "arm_sve": "ArmSve", "llvm": "Llvm", "ptr": "Ptr", "quant": "Quant", "rocdl": "Rocdl", "spirv": "Spirv", "tosa": "Tosa", "xegpu": "XeGpu"}


def git_mv(a, b):
    subprocess.run(["git", "mv", str(a), str(b)], cwd=ROOT, check=True)


def main():
    for d, rules in MOVE.items():
        src, dst = SRC / "verifier" / f"{d}.rs", SRC / "dialects" / d / "_verify.rs"
        git_mv(src, dst)
        t = dst.read_text()
        t = t.replace("use super::{DialectRules, Invalid, Verifier};", "use crate::{DialectRules, Invalid, Verifier};")
        t = t.replace("pub(super) ", "pub(crate) ")
        if d == "spirv":
            t = t.replace("mod enums;", "use super::_enums as enums;")
            # _enums.rs (a sibling now, not a child) builds its SpirvEnum values
            for f in ("mnemonic: &'static str", "name: &'static str", "bits: bool", "cases: &'static [(&'static str, u32)]"):
                t = t.replace(f"\n    {f},", f"\n    pub(crate) {f},", 1)
        dst.write_text(t)
        m = SRC / "dialects" / d / "mod.rs"
        mt = m.read_text()
        extra = "mod _enums;\n" if d == "spirv" else ""
        mt = mt.rstrip("\n") + f"\n\n// the dialect's verification rules (registered with the dialect by MlirOpt::upstream)\n{extra}mod _verify;\npub(crate) use _verify::{rules} as Rules;\n"
        m.write_text(mt)
    git_mv(SRC / "verifier/spirv/enums.rs", SRC / "dialects/spirv/_enums.rs")
    e = SRC / "dialects/spirv/_enums.rs"
    e.write_text(e.read_text().replace("use super::SpirvEnum;", "use super::_verify::SpirvEnum;"))
    # verifier.rs: no modules of the dialects, no list of them
    v = SRC / "verifier.rs"
    t = v.read_text()
    for d in MOVE:
        t = re.sub(rf"(?m)^mod {d};\n\n?", "", t)
    t = re.sub(r"const DIALECTS: &\[&dyn DialectRules\] = &\[[^\]]*\];\n\n", "", t)
    t = t.replace("DIALECTS.iter().copied().find(|d| d.namespace() == ns).or_else(|| opt.dialect_rules(ns))",
                  "if ns == \"builtin\" { Some(&builtin::Builtin) } else { opt.dialect_rules(ns) }")
    v.write_text(t)
    b = SRC / "verifier/builtin.rs"
    b.write_text(b.read_text().replace("super::quant::Quant::canonical(&text)", "crate::dialects::quant::Rules::canonical(&text)"))
    # MlirOpt::upstream: each dialect's rules with it
    o = SRC / "mliropt.rs"
    t = o.read_text()
    for d in MOVE:
        load = re.search(rf'(?m)^(\s*)#\[cfg\(feature = "dialect.{d}"\)\]\n\s*opt\.load\({d}::\w+\);\n', t)
        ind = load[1]
        t = t[:load.end()] + f'{ind}#[cfg(feature = "dialect.{d}")]\n{ind}opt.rules(crate::dialects::{d}::Rules);\n' + t[load.end():]
    o.write_text(t)


if __name__ == "__main__":
    import sys as _sys
    if "--check" in _sys.argv:  # P1-3: rerun on <before> in memory, compare with the move commit (replay.py)
        _sys.path.insert(0, __import__("os").path.dirname(__import__("os").path.abspath(__file__)))
        from replay import check as _check
        _sys.exit(_check(__file__, _sys.argv))
    main()
