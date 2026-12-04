#!/usr/bin/env python3
"""Gives each spirv.Tosa op that has no `format = ".."` its ODS `assemblyFormat`, read from MLIR
23.1.5's include/mlir/Dialect/SPIRV/IR/SPIRVTosaOps.td (whitespace collapsed, `type(operands)` and
`type(results)` spelled out as the op's groups).

    python3 scripts/restructure/spirv_tosa_formats.py [--check]
"""

import re
import sys
from pathlib import Path

DIALECT = Path(__file__).resolve().parents[2] / "crates" / "mlirformat" / "src" / "dialects" / "spirv"
TD = Path.home() / "llvm-project" / "mlir" / "include" / "mlir" / "Dialect" / "SPIRV" / "IR" / "SPIRVTosaOps.td"


def formats():
    td = TD.read_text()
    out = {}
    for m in re.finditer(r'^def \w+ : SPIRV_Tosa\w*<"(\w+)"(.*?)^}', td, re.S | re.M):
        f = re.search(r"let assemblyFormat = \[\{(.*?)\}\];", m.group(2), re.S)
        if f:
            out["spirv.Tosa." + m.group(1)] = " ".join(f.group(1).split())
    return out


def expand(fmt, src):
    """`type(operands)` / `type(results)` as the list of the op's operand / result groups, in their
    order (`type($input, $weight)`), as the format reader takes them"""
    struct = src[src.index("pub struct"):]
    struct = struct[:struct.index("\n}")]
    operands = []
    for m in re.finditer(r"((?:    #\[[^\n]*\]\n)*)    pub (\w+):", struct):
        attrs, field = m.groups()
        if "#[slot(" in attrs:
            n = re.search(r'name = "(\w+)"', attrs)
            operands.append(n.group(1) if n else field)
    results = re.search(r"\bresults\(([\w, ]+)\)", src).group(1).replace(" ", "").split(",")
    names = lambda xs: "type(" + ", ".join("$" + x for x in xs) + ")"
    return fmt.replace("type(operands)", names(operands)).replace("type(results)", names(results))


def main():
    check = "--check" in sys.argv
    bad = edits = 0
    for op, fmt in sorted(formats().items()):
        files = [f for f in DIALECT.glob("tosa_*.rs") if f'#[mlir::op("{op}"' in f.read_text()]
        if len(files) != 1:
            print(f"{op}: {len(files)} files")
            bad += 1
            continue
        f = files[0]
        src = f.read_text()
        head = re.search(rf'#\[mlir::op\("{re.escape(op)}"[^\n]*', src).group(0)
        if "format = " in head:
            # an earlier run's `type(operands)`, now spelled out
            if "type(operands)" in head or "type(results)" in head:
                src = src.replace(head, head.replace("type(operands)", expand("type(operands)", src)).replace("type(results)", expand("type(results)", src)), 1)
                f.write_text(src)
                edits += 1
            continue
        if check:
            print(f"{f.name}: no format")
            bad += 1
            continue
        fmt = expand(fmt, src)
        esc = fmt.replace("\\", "\\\\").replace('"', '\\"')
        src = src.replace(f'#[mlir::op("{op}"', f'#[mlir::op("{op}", format = "{esc}"', 1)
        f.write_text(src)
        edits += 1
    print(f"spirv_tosa_formats: {edits} ops given their format, {bad} problems")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
