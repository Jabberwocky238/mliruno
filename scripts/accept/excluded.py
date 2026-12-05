#!/usr/bin/env python3
"""Writes crates/mlirformat/tests/fixtures/excluded.txt: the corpus chunks that hold something no
MLIR 23.1.5 upstream dialect defines (SPEC P1-7).

    python3 scripts/accept/excluded.py [--check]

The reference files were made with `mlir-opt --allow-unregistered-dialect`, so some chunks hold ops,
attributes or types of dialects that are not upstream (`"foo.bar"`, the test dialect, ...) or the
test library's transform extensions (`transform.test_*`). Which ones is read from the reference text
alone, never from mlirformat's parser:

- `tests/corpus/generic/<file>`: every op is written `"<ns>.<name>"(`, an op of no dialect
  `"<name>"(`; dialect attributes and types `#<ns>.` / `!<ns>.` (outside string literals).
- `tests/corpus/upstream/<file>`: chunk `k` is judged by chunk `k` of the generic file of the same
  name (every upstream file has one, chunk for chunk); a chunk mlir-opt rejects has no generic
  text, so its own text is scanned (ops `"<ns>.x"(`, `= <ns>.x`, `<ns>.x` at a line start).

One line per excluded chunk: `<generic|upstream>/<file>\\t<chunk>\\t<what, comma separated>`.
`--check` exits 1 when the file on disk differs from what this script writes.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CORPUS = ROOT / "tests" / "corpus"
OUT = ROOT / "crates" / "mlirformat" / "tests" / "fixtures" / "excluded.txt"

# The 47 dialects of SPEC phase 1, builtin, and dlti (upstream; only its attributes occur, read as
# dialect attributes)
UPSTREAM = set(
    "acc affine amdgpu arith arm_neon arm_sme arm_sve async bufferization builtin cf complex dlti "
    "emitc func gpu index irdl linalg llvm math memref ml_program mpi nvgpu nvvm omp pdl pdl_interp "
    "ptr quant rocdl scf shape shard smt sparse_tensor spirv tensor tosa transform ub vcix vector "
    "wasmssa x86 xegpu xevm".split()
)

STRING = re.compile(r'"(?:[^"\\]|\\.)*"')
COMMENT = re.compile(r"//.*")
GENERIC_OP = re.compile(r'"([A-Za-z_][\w$]*\.[\w$.]+)"\(')
# an op of no dialect (`"foo"() : () -> index`): where an op starts, after `=` or at a line's start
BARE_OP = re.compile(r'(?:=\s*|^\s*)"([A-Za-z_][\w$-]*)"\(', re.M)
CUSTOM_OP = re.compile(r'(?:=\s*|^\s*)([A-Za-z_][\w$]*\.[\w$.]+)\b', re.M)
DIALECT_VALUE = re.compile(r'(?<![\w"%^@])([#!])([A-Za-z_]\w*)\.\w')


# ops of an upstream dialect's namespace that the dialect does not define (mlir-opt reads them only
# with --allow-unregistered-dialect, or as the shape dialect's allowUnknownOperations lets
# them): MLIR 23.1.5's ShapeOps.td has no `unknown_shape` and no `print` (its op is `debug_print`)
UNDEFINED_OPS = {"shape.unknown_shape", "shape.print"}


def foreign_op(name: str) -> bool:
    ns, rest = name.split(".", 1)
    if ns not in UPSTREAM or name in UNDEFINED_OPS:
        return True
    # the test library's transform extensions: only mlir-opt's test build registers them
    return ns == "transform" and any(s == "test" or s.startswith("test_") for s in rest.split("."))


def foreign(chunk: str, custom: bool) -> list[str]:
    if custom:
        # a source file's comments (`// CHECK: "foo.bar"(`) are not its ops
        chunk = "\n".join(l for l in chunk.splitlines() if not l.lstrip().startswith("//"))
    found = {n for n in GENERIC_OP.findall(chunk) if foreign_op(n)}
    found |= set(BARE_OP.findall(chunk))
    bare = COMMENT.sub("", STRING.sub('""', chunk))
    if custom:
        found |= {n for n in CUSTOM_OP.findall(bare) if n.split(".", 1)[0] not in UPSTREAM}
    found |= {k + ns for k, ns in DIALECT_VALUE.findall(bare) if ns not in UPSTREAM}
    return sorted(found)


def chunks(path: Path) -> list[str]:
    return path.read_text(errors="replace").split("// -----")


# Chunks of upstream dialects that mlir-opt itself prints so that reading its output back and
# printing again differs (no fixed point), which P1-5 checks: excluded by name, the reason after
# (user 2026-12-04)
NOT_FIXED_POINT = {
    # spirv.Switch's custom form leaves out a successor of no case literal: printed again, the
    # block loses its predecessor (`// pred: ^bb0` becomes `// no predecessors`)
    ("upstream/SPIRV__IR__control-flow-ops.mlir", 60): "mlir-opt-not-a-fixed-point",
    # an affine map mlir-opt keeps nested to the right prints `a + -(b) + c`, which reads back
    # nested to the left and prints `a - (b) + c`
    ("generic/Affine__simplify-structures.mlir", 8): "mlir-opt-not-a-fixed-point",
}


def lines() -> list[str]:
    out = []
    for path in sorted((CORPUS / "generic").glob("*.mlir")):
        for k, chunk in enumerate(chunks(path)):
            if what := foreign(chunk, custom=False):
                out.append(f"generic/{path.name}\t{k}\t{','.join(what)}")
            elif why := NOT_FIXED_POINT.get((f"generic/{path.name}", k)):
                out.append(f"generic/{path.name}\t{k}\t{why}")
    for path in sorted((CORPUS / "upstream").glob("*.mlir")):
        generic = chunks(CORPUS / "generic" / path.name)
        for k, chunk in enumerate(chunks(path)):
            g = generic[k].strip()
            what = foreign(g, custom=False) if g else foreign(chunk, custom=True)
            if what:
                out.append(f"upstream/{path.name}\t{k}\t{','.join(what)}")
            elif why := NOT_FIXED_POINT.get((f"upstream/{path.name}", k)):
                out.append(f"upstream/{path.name}\t{k}\t{why}")
    return out


def main():
    text = "".join(l + "\n" for l in lines())
    if "--check" in sys.argv[1:]:
        same = OUT.exists() and OUT.read_text() == text
        print("excluded.txt", "up to date" if same else "differs")
        sys.exit(0 if same else 1)
    OUT.write_text(text)
    print(f"{OUT.relative_to(ROOT)}: {len(text.splitlines())} chunks")


if __name__ == "__main__":
    main()
