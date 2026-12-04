#!/usr/bin/env python3
"""Narrows the `execution_scope` of the SPIR-V group ops to the scopes MLIR 23.1.5 admits: their ODS
`PredOpTrait` "execution_scope must be 'Workgroup' or 'Subgroup'" (or 'Subgroup' alone), read from the
build's generated verifier (SPIRVOps.cpp.inc), written as the op's `ods("execution_scope" =
C::DialectCases("spirv.scope", Pick::OneOf(&[..])))`.

    python3 scripts/restructure/spirv_scopes.py [--check] [<llvm build dir>]
"""

import re
import sys
from pathlib import Path

DIALECT = Path(__file__).resolve().parents[2] / "crates" / "mlirformat" / "src" / "dialects" / "spirv"
args = [a for a in sys.argv[1:] if not a.startswith("--")]
INC = Path(args[0] if args else Path.home() / "llvm-project" / "build-mlir") / "tools" / "mlir" / "include" / "mlir" / "Dialect" / "SPIRV" / "IR"
CHECK = "--check" in sys.argv


def truth():
    src = (INC / "SPIRVOps.cpp.inc").read_text()
    h = (INC / "SPIRVOps.h.inc").read_text()
    out = {}
    for m in re.finditer(r"::llvm::LogicalResult (\w+)::verifyInvariantsImpl\(\) \{(.*?)\n\}\n", src, re.S):
        cls, body = m.groups()
        for s in re.findall(r'failed to verify that execution_scope must be ([^"]+)"', body):
            n = re.search(rf"class {cls} : public ::mlir::Op<{cls}\b.*?StringLiteral\(\"([\w.]+)\"\)", h, re.S)
            out[n.group(1)] = re.findall(r"'(\w+)'", s)
    return out


def main():
    bad = edits = 0
    for op, allowed in sorted(truth().items()):
        files = [f for f in DIALECT.glob("*.rs") if f'#[mlir::op("{op}"' in f.read_text()]
        if len(files) != 1:
            print(f"{op}: {len(files)} files")
            bad += 1
            continue
        f = files[0]
        src = f.read_text()
        want = '"execution_scope" = C::DialectCases("spirv.scope", Pick::OneOf(&[' + ", ".join(f'"{a}"' for a in allowed) + "]))"
        if want in src:
            continue
        new, n = re.subn(r'"execution_scope" = C::DialectCases\("spirv\.scope", Pick::OneOf\(&\[[^\]]*\]\)\)', want, src, count=1)
        if n != 1:
            print(f"{f.name}: no execution_scope ods")
            bad += 1
            continue
        if CHECK:
            print(f"{f.name}: execution_scope is not {allowed}")
            bad += 1
            continue
        f.write_text(new)
        edits += 1
    print(f"spirv_scopes: {edits} ops narrowed, {bad} problems")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
