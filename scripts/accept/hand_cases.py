#!/usr/bin/env python3
"""SPEC phase 1, P1-10: a case for each op the other scripts found none for (no corpus use, no doc
example, no upstream test piece mlir-opt takes), from an input written here by hand. The
expectations are mlir-opt 23.1.5's, as for every case; an input it does not take is reported, not
written.

    python3 scripts/accept/hand_cases.py [--only NAME ..]
"""
import argparse
import re
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from op_cases import FMT, run, tests_block  # noqa: E402

BUSY = set(subprocess.run(["git", "diff", "--name-only"], capture_output=True, text=True, cwd=Path(__file__).parents[2]).stdout.split())

VP = "llvm.func @f(%i: i32, %f: f32, %A: vector<8xi32>, %B: vector<8xi32>, %F: vector<8xf32>, %G: vector<8xf32>, %mask: vector<8xi1>, %evl: i32) {{\n  {}\n  llvm.return\n}}\n"


def vp_reduce(op, float_=False):
    s, v = ("%f", "%F") if float_ else ("%i", "%A")
    t, vt = ("f32", "vector<8xf32>") if float_ else ("i32", "vector<8xi32>")
    return VP.format(f'%r = "llvm.intr.vp.reduce.{op}"({s}, {v}, %mask, %evl) : ({t}, {vt}, vector<8xi1>, i32) -> {t}')


INPUTS = {
    **{f"llvm.intr.vp.reduce.{o}": vp_reduce(o) for o in ["and", "mul", "or", "smax", "smin", "umax", "umin", "xor"]},
    **{f"llvm.intr.vp.reduce.{o}": vp_reduce(o, True) for o in ["fadd", "fmax", "fmin", "fmul"]},
    "llvm.intr.vp.merge": VP.format('%r = "llvm.intr.vp.merge"(%mask, %A, %B, %evl) : (vector<8xi1>, vector<8xi32>, vector<8xi32>, i32) -> vector<8xi32>'),
    "llvm.intr.vp.select": VP.format('%r = "llvm.intr.vp.select"(%mask, %A, %B, %evl) : (vector<8xi1>, vector<8xi32>, vector<8xi32>, i32) -> vector<8xi32>'),
    "llvm.intr.vp.sitofp": VP.format('%r = "llvm.intr.vp.sitofp"(%A, %mask, %evl) : (vector<8xi32>, vector<8xi1>, i32) -> vector<8xf32>'),
    "llvm.intr.vp.uitofp": VP.format('%r = "llvm.intr.vp.uitofp"(%A, %mask, %evl) : (vector<8xi32>, vector<8xi1>, i32) -> vector<8xf32>'),
}

GPU_SPARSE = "func.func @f(%t: !gpu.async.token, %a: !gpu.sparse.spmat_handle, %b: !gpu.sparse.spmat_handle, %c: !gpu.sparse.spmat_handle, %x: !gpu.sparse.dntensor_handle, %y: !gpu.sparse.dntensor_handle, %d: !gpu.sparse.spgemmop_handle, %sz: index, %buf: memref<?xf64>, %pos: memref<?xindex>, %crd: memref<?xindex>, %val: memref<?xf64>) {{\n  {}\n  return\n}}\n"

INPUTS.update({
    "gpu.host_unregister": "func.func @f(%m: memref<*xf32>) {\n  gpu.host_unregister %m : memref<*xf32>\n  return\n}\n",
    "gpu.spmv": GPU_SPARSE.format("%r = gpu.spmv async [%t] %a, %x, %y, %buf : memref<?xf64> into f64"),
    "gpu.sddmm": GPU_SPARSE.format("%r = gpu.sddmm async [%t] %x, %y, %a, %buf : memref<?xf64> into f64"),
    "gpu.set_csr_pointers": GPU_SPARSE.format("%r = gpu.set_csr_pointers async [%t] %a, %pos, %crd, %val : memref<?xindex>, memref<?xindex>, memref<?xf64>"),
    "gpu.spgemm_work_estimation_or_compute": GPU_SPARSE.format("%n, %r = gpu.spgemm_work_estimation_or_compute async [%t] {COMPUTE} %a, %b, %c, %d, %sz, %buf : f64 into memref<?xf64>"),
    "acc.reduction_combine_region": "func.func @f(%a: memref<i32>, %b: memref<i32>) {\n  acc.reduction_combine_region %a into %b : memref<i32> {\n    acc.yield\n  }\n  return\n}\n",
    "linalg.quantized_batch_matmul": "func.func @f(%a: tensor<2x3x4xi8>, %b: tensor<2x4x5xi8>, %az: i32, %bz: i32, %c: tensor<2x3x5xi32>) -> tensor<2x3x5xi32> {\n  %r = linalg.quantized_batch_matmul ins(%a, %b, %az, %bz : tensor<2x3x4xi8>, tensor<2x4x5xi8>, i32, i32) outs(%c : tensor<2x3x5xi32>) -> tensor<2x3x5xi32>\n  return %r : tensor<2x3x5xi32>\n}\n",
})


def op_files():
    out = {}
    for f in sorted((FMT / "src/dialects").rglob("*.rs")):
        if f.name.startswith("_") or f.name == "mod.rs":
            continue
        t = f.read_text()
        if "mlir_cases!" in t or str(f.relative_to(Path(__file__).parents[2])) in BUSY:
            continue
        for m in re.finditer(r'#\[mlir::op\("([^"]+)"', t):
            out[m[1]] = f
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--only", action="append")
    opts = ap.parse_args()
    files = op_files()
    wrote, refused = 0, {}
    for name, text in INPUTS.items():
        if name not in files or (opts.only and name not in opts.only):
            continue
        rc, custom, err = run([], text)
        rc2, generic, err2 = run(["--mlir-print-op-generic"], text) if rc == 0 else (1, "", err)
        if rc or rc2 or f'"{name}"' not in generic:
            refused[name] = err or err2 or "the op is not in it"
            continue
        base = re.sub(r"\W", "_", name.split(".", 1)[1]).lower()
        base = "op_" + base if base[0].isdigit() else base
        f = files[name]
        f.write_text(f.read_text().rstrip("\n") + "\n\n" + tests_block([("accept", f"{base}_hand", text, custom, generic)]))
        wrote += 1
    for name, why in refused.items():
        print(f"refused {name}: {why}")
    print(f"{wrote} cases written, {len(refused)} inputs refused")


if __name__ == "__main__":
    main()
