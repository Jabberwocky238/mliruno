#!/usr/bin/env python3
"""Puts on each op's #[mlir::op(..)] the fixed name MLIR 23.1.5 gives its first result in the custom
form (its `getAsmResultNames` / `OpAsmOpInterface`): `asm_name = "alloc"`.

    python3 scripts/restructure/asm_names.py           edit the op files
    python3 scripts/restructure/asm_names.py --check   exit 1 unless every op has its name

The names were read from MLIR's sources (lib/Dialect/*/IR/*.cpp and the .td files): the ops whose
`getAsmResultNames` is one `setNameFn(<first result>, "<name>")`. Ops that compute their names
(arith.constant `%c0_i32`, spirv.Constant, index.constant, the gpu index ops, ...) write a function
by hand (`asm_names = ..`), not here.
"""

import re
import sys
from pathlib import Path

DIALECTS = Path(__file__).resolve().parents[2] / "crates" / "mlirformat" / "src" / "dialects"

NAMES = [
    ("complex.constant", "cst"),
    ("func.constant", "f"),
    ("memref.alloc", "alloc"),
    ("memref.alloca", "alloca"),
    ("memref.assume_alignment", "assume_align"),
    ("memref.cast", "cast"),
    ("memref.dim", "dim"),
    ("memref.extract_aligned_pointer_as_index", "intptr"),
    ("memref.memory_space_cast", "memspacecast"),
    ("memref.reinterpret_cast", "reinterpret_cast"),
    ("memref.collapse_shape", "collapse_shape"),
    ("memref.expand_shape", "expand_shape"),
    ("memref.reshape", "reshape"),
    ("memref.subview", "subview"),
    ("memref.transpose", "transpose"),
    ("memref.view", "view"),
    ("shard.sharding", "sharding"),
    ("shard.shard", "sharding_annotated"),
    ("shard.process_linear_index", "proc_linear_idx"),
    ("shard.process_multi_index", "proc_linear_idx"),
    ("shard.grid_shape", "grid_shape"),
    ("shard.shard_shape", "shard_shape"),
    ("shard.all_gather", "all_gather"),
    ("shard.all_reduce", "all_reduce"),
    ("shard.all_slice", "all_slice"),
    ("shard.all_to_all", "all_to_all"),
    ("shard.broadcast", "broadcast"),
    ("shard.gather", "gather"),
    ("shard.recv", "recv"),
    ("shard.reduce", "reduce"),
    ("shard.reduce_scatter", "reduce_scatter"),
    ("shard.scatter", "scatter"),
    ("shard.send", "send"),
    ("shard.shift", "shift"),
    ("tensor.cast", "cast"),
    ("tensor.concat", "concat"),
    ("tensor.dim", "dim"),
    ("tensor.extract", "extracted"),
    ("tensor.from_elements", "from_elements"),
    ("tensor.gather", "gather"),
    ("tensor.insert", "inserted"),
    ("tensor.generate", "generated"),
    ("tensor.rank", "rank"),
    ("tensor.reshape", "reshape"),
    ("tensor.collapse_shape", "collapsed"),
    ("tensor.expand_shape", "expanded"),
    ("tensor.extract_slice", "extracted_slice"),
    ("tensor.insert_slice", "inserted_slice"),
    ("tensor.pad", "padded"),
    ("tensor.scatter", "scatter"),
    ("tensor.splat", "splat"),
    ("linalg.map", "mapped"),
    ("linalg.reduce", "reduced"),
    ("linalg.transpose", "transposed"),
    ("linalg.broadcast", "broadcasted"),
    ("linalg.pack", "pack"),
    ("linalg.unpack", "unpack"),
    ("vector.vscale", "vscale"),
]


def main():
    check = "--check" in sys.argv
    bad = 0
    for op, name in NAMES:
        files = [f for f in (DIALECTS / op.split(".")[0]).glob("*.rs") if f'#[mlir::op("{op}"' in f.read_text()]
        if len(files) != 1:
            print(f"{op}: {len(files)} files define it")
            bad += 1
            continue
        f = files[0]
        src = f.read_text()
        want = f'#[mlir::op("{op}", asm_name = "{name}"'
        if want in src:
            continue
        if check:
            print(f"{f.relative_to(DIALECTS)}: no asm_name = \"{name}\"")
            bad += 1
            continue
        src, n = re.subn(rf'#\[mlir::op\("{re.escape(op)}"', want, src, count=1)
        assert n == 1, op
        f.write_text(src)
    print(f"asm_names: {len(NAMES)} ops, {bad} {'missing' if check else 'not found'}")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
