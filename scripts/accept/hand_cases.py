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
import variant_cases as vc  # noqa: E402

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

# P1-11: the ops no dialect case had (vcix has none: mlir-opt 23.1.5 does not register it)
TRANSFORM_MAIN = "module attributes {{transform.with_named_sequence}} {{\n  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {{\n{}\n    transform.yield\n  }}\n}}\n"
INPUTS.update({
 "omp.scan": "omp.declare_reduction @add_f32 : f32 init {\n^bb0(%arg: f32):\n  %0 = llvm.mlir.constant(0.0 : f32) : f32\n  omp.yield (%0 : f32)\n} combiner {\n^bb1(%arg0: f32, %arg1: f32):\n  %1 = llvm.fadd %arg0, %arg1 : f32\n  omp.yield (%1 : f32)\n}\n\nfunc.func @f(%lb: index, %ub: index, %step: index, %p: !llvm.ptr) {\n  omp.wsloop reduction(mod: inscan, @add_f32 %p -> %prv : !llvm.ptr) {\n    omp.loop_nest (%iv) : index = (%lb) to (%ub) step (%step) {\n      omp.scan inclusive(%prv : !llvm.ptr)\n      omp.yield\n    }\n  }\n  return\n}\n",
 "pdl.apply_native_rewrite": "pdl.pattern @p : benefit(1) {\n  %root = operation \"foo.op\"\n  rewrite %root {\n    %r = apply_native_rewrite \"NativeRewrite\"(%root : !pdl.operation) : !pdl.operation\n    replace %root with %r\n  }\n}\n",
 "rocdl.mfma.f32.32x32x16.fp8.fp8": "llvm.func @f(%a: i64, %b: i64, %c: vector<16xf32>) -> vector<16xf32> {\n  %r = rocdl.mfma.f32.32x32x16.fp8.fp8 %a, %b, %c, 0, 0, none : (i64, i64, vector<16xf32>) -> vector<16xf32>\n  llvm.return %r : vector<16xf32>\n}\n",
 "shape.debug_print": "func.func @f(%s: !shape.shape) -> !shape.shape {\n  %r = \"shape.debug_print\"(%s) : (!shape.shape) -> !shape.shape\n  return %r : !shape.shape\n}\n",
 "shape.value_as_shape": "func.func @f(%t: tensor<2xindex>) -> !shape.shape {\n  %r = shape.value_as_shape %t : tensor<2xindex> -> !shape.shape\n  return %r : !shape.shape\n}\n",
 "shape.function_library": "shape.function_library @shape_lib {\n  func @same_result_shape(%arg: !shape.value_shape) -> !shape.shape {\n    %0 = shape_of %arg : !shape.value_shape -> !shape.shape\n    return %0 : !shape.shape\n  }\n} mapping {\n  test.same_operand_result_type = @same_result_shape\n}\n",
 "shape.func": "shape.function_library @shape_lib {\n  func @same_result_shape(%arg: !shape.value_shape) -> !shape.shape {\n    %0 = shape_of %arg : !shape.value_shape -> !shape.shape\n    return %0 : !shape.shape\n  }\n} mapping {\n  test.same_operand_result_type = @same_result_shape\n}\n",
 "shape.return": "shape.function_library @shape_lib {\n  func @same_result_shape(%arg: !shape.value_shape) -> !shape.shape {\n    %0 = shape_of %arg : !shape.value_shape -> !shape.shape\n    return %0 : !shape.shape\n  }\n} mapping {\n  test.same_operand_result_type = @same_result_shape\n}\n",
 "transform.alternatives": TRANSFORM_MAIN.format("    transform.alternatives %arg0 : !transform.any_op {\n    ^bb0(%a: !transform.any_op):\n      transform.yield\n    }, {\n    ^bb0(%b: !transform.any_op):\n      transform.yield\n    }"),
 "transform.annotate": TRANSFORM_MAIN.format("    %p = transform.param.constant 2 -> !transform.param<i64>\n    transform.annotate %arg0 \"new_attr\" = %p : !transform.any_op, !transform.param<i64>\n    transform.annotate %arg0 \"unit_attr\" : !transform.any_op"),
 "transform.apply_conversion_patterns.gpu.gpu_to_rocdl": TRANSFORM_MAIN.format("    transform.apply_conversion_patterns to %arg0 {\n      transform.apply_conversion_patterns.gpu.gpu_to_rocdl chipset = \"gfx942\"\n    } with type_converter {\n      transform.apply_conversion_patterns.memref.memref_to_llvm_type_converter\n    } : !transform.any_op"),
 "transform.irdl.collect_matching": TRANSFORM_MAIN.format("    %0 = transform.irdl.collect_matching in %arg0 : (!transform.any_op) -> (!transform.any_op){\n    ^bb0(%arg1: !transform.any_op):\n      irdl.dialect @test {\n        irdl.operation @whatever {\n          %0 = irdl.is i32\n          irdl.operands(x: %0)\n        }\n      }\n    }"),
 "transform.payload": "module attributes {transform.with_named_sequence} {\n  transform.payload attributes {normal_forms = []} {\n    builtin.module {\n    }\n  }\n}\n",
 "transform.structured.replace": TRANSFORM_MAIN.format("    %0 = transform.structured.match ops{[\"func.func\"]} in %arg0 : (!transform.any_op) -> !transform.any_op\n    %1 = transform.structured.replace %0 {\n      builtin.module {\n      }\n    } : (!transform.any_op) -> !transform.any_op"),
 "wasmssa.block": "wasmssa.func @f() -> i32 {\n  wasmssa.block : {\n    %c = wasmssa.const 1 : i32\n    wasmssa.block_return %c : i32\n  }> ^bb1\n^bb1(%r: i32):\n  wasmssa.return %r : i32\n}\n",
 "wasmssa.loop": "wasmssa.func @f() -> i32 {\n  wasmssa.loop : {\n    %c = wasmssa.const 1 : i32\n    wasmssa.block_return %c : i32\n  }> ^bb1\n^bb1(%r: i32):\n  wasmssa.return %r : i32\n}\n",
 "wasmssa.branch_if": "wasmssa.func @f(%x: !wasmssa<local ref to i32>) -> i32 {\n  wasmssa.block : {\n    %c = wasmssa.const 1 : i32\n    wasmssa.branch_if %c to level 0 else ^bb1\n  ^bb1:\n    wasmssa.block_return\n  }> ^bb1\n^bb1:\n  %r = wasmssa.const 2 : i32\n  wasmssa.return %r : i32\n}\n",
 "wasmssa.extend": "wasmssa.func @f() -> i32 {\n  %c = wasmssa.const 10 : i32\n  %r = wasmssa.extend 8 low bits from %c : i32\n  wasmssa.return %r : i32\n}\n",
 "wasmssa.extend_i32_u": "wasmssa.func @f() -> i64 {\n  %c = wasmssa.const 10 : i32\n  %r = wasmssa.extend_i32_u %c to i64\n  wasmssa.return %r : i64\n}\n",
 "xegpu.init_nbarrier": "gpu.module @m {\n  gpu.func @f() {\n    %a = arith.constant 1 : i8\n    %b = arith.constant 16 : i8\n    %n = xegpu.init_nbarrier %a, %b : i8, i8 -> !xegpu.nbarrier\n    gpu.return\n  }\n}\n",
 "xegpu.nbarrier_arrive": "gpu.module @m {\n  gpu.func @f(%n: !xegpu.nbarrier) {\n    xegpu.nbarrier_arrive %n : !xegpu.nbarrier\n    gpu.return\n  }\n}\n",
 "xegpu.nbarrier_wait": "gpu.module @m {\n  gpu.func @f(%n: !xegpu.nbarrier) {\n    xegpu.nbarrier_wait %n : !xegpu.nbarrier\n    gpu.return\n  }\n}\n",
 "xegpu.truncf": "gpu.module @m {\n  gpu.func @f(%a: vector<8x16xf16>) {\n    %r = xegpu.truncf %a : vector<8x16xf16> -> vector<8x16xf8E5M2>\n    gpu.return\n  }\n}\n",
 "xegpu.atomic_rmw": "gpu.module @m {\n  gpu.func @f(%t: !xegpu.tensor_desc<16xf32>, %v: vector<16xf32>, %m: vector<16xi1>) {\n    %r = xegpu.atomic_rmw addf %t, %m, %v : !xegpu.tensor_desc<16xf32>, vector<16xi1>, vector<16xf32> -> vector<16xf32>\n    gpu.return\n  }\n}\n",
})


INPUTS["cf.cond_br"] = "func.func @f(%c: i1, %x: i32) -> i32 {\n  cf.cond_br %c, ^bb1(%x : i32), ^bb2\n^bb1(%a: i32):\n  return %a : i32\n^bb2:\n  return %x : i32\n}\n"
INPUTS["llvm.cond_br"] = "#loop = #llvm.loop_annotation<disableNonforced = true>\nllvm.func @f(%c: i1, %x: i32) -> i32 {\n  llvm.cond_br %c, ^bb1(%x : i32), ^bb2(%x : i32) {loop_annotation = #loop}\n^bb1(%a: i32):\n  llvm.return %a : i32\n^bb2(%b: i32):\n  llvm.return %b : i32\n}\n"
# the ops that read a hardware id, given a `range` (the checklist's `range: set`)
RANGED = [
    "nvvm.read.ptx.sreg.cluster.ctaid.x",
    "nvvm.read.ptx.sreg.cluster.ctaid.y",
    "nvvm.read.ptx.sreg.cluster.ctaid.z",
    "nvvm.read.ptx.sreg.cluster.ctarank",
    "nvvm.read.ptx.sreg.cluster.nctaid.x",
    "nvvm.read.ptx.sreg.cluster.nctaid.y",
    "nvvm.read.ptx.sreg.cluster.nctaid.z",
    "nvvm.read.ptx.sreg.cluster.nctarank",
    "nvvm.read.ptx.sreg.clusterid.x",
    "nvvm.read.ptx.sreg.clusterid.y",
    "nvvm.read.ptx.sreg.clusterid.z",
    "nvvm.read.ptx.sreg.ctaid.x",
    "nvvm.read.ptx.sreg.ctaid.y",
    "nvvm.read.ptx.sreg.ctaid.z",
    "nvvm.read.ptx.sreg.gridid",
    "nvvm.read.ptx.sreg.laneid",
    "nvvm.read.ptx.sreg.nclusterid.x",
    "nvvm.read.ptx.sreg.nclusterid.y",
    "nvvm.read.ptx.sreg.nclusterid.z",
    "nvvm.read.ptx.sreg.nctaid.x",
    "nvvm.read.ptx.sreg.nctaid.y",
    "nvvm.read.ptx.sreg.nctaid.z",
    "nvvm.read.ptx.sreg.nsmid",
    "nvvm.read.ptx.sreg.ntid.x",
    "nvvm.read.ptx.sreg.ntid.y",
    "nvvm.read.ptx.sreg.ntid.z",
    "nvvm.read.ptx.sreg.nwarpid",
    "nvvm.read.ptx.sreg.smid",
    "nvvm.read.ptx.sreg.warpid",
    "nvvm.read.ptx.sreg.warpsize",
    "rocdl.cluster.id.x",
    "rocdl.cluster.id.y",
    "rocdl.cluster.id.z",
    "rocdl.workgroup.id.x",
    "rocdl.workgroup.id.y",
    "rocdl.workgroup.id.z",
    "rocdl.workitem.id.y",
    "rocdl.workitem.id.z",
    "xevm.group_count.x",
    "xevm.group_count.y",
    "xevm.group_count.z",
    "xevm.group_id.x",
    "xevm.group_id.y",
    "xevm.group_id.z",
    "xevm.lane_id",
    "xevm.local_id.x",
    "xevm.local_id.y",
    "xevm.local_id.z",
    "xevm.local_size.x",
    "xevm.local_size.y",
    "xevm.local_size.z",
    "xevm.subgroup_id",
    "xevm.subgroup_size",
]
INPUTS.update({o: f"llvm.func @f() -> i32 {{\n  %0 = {o} range <i32, 0, 64> : i32\n  llvm.return %0 : i32\n}}\n" for o in RANGED})
# linalg ops whose cases are all on tensors: the same op on memrefs (no results; the checklist's
# `result_tensors: empty`), its `ins`/`outs` (and attributes) from the op file's first case that
# has them, each tensor type made a memref of its shape and element type
ON_MEMREFS = [
    "linalg.conv_2d_nchw_fchw",
    "linalg.conv_2d_nchw_fchw_q",
    "linalg.conv_2d_ngchw_gfchw",
    "linalg.conv_2d_nhwc_fhwc_q",
    "linalg.conv_2d_nhwc_hwcf_q",
    "linalg.conv_2d_nhwgc_gfhwc_q",
    "linalg.conv_3d_ndhwc_dhwcf_q",
    "linalg.depthwise_conv_1d_ncw_cw",
    "linalg.depthwise_conv_1d_nwc_wcm",
    "linalg.depthwise_conv_2d_nhwc_hwc_q",
    "linalg.depthwise_conv_2d_nhwc_hwcm_q",
    "linalg.depthwise_conv_3d_ncdhw_cdhw",
    "linalg.depthwise_conv_3d_ndhwc_dhwc",
    "linalg.depthwise_conv_3d_ndhwc_dhwcm",
    "linalg.fill_rng_2d",
    "linalg.pooling_nchw_max",
    "linalg.pooling_ncw_max",
    "linalg.pooling_nhwc_max_unsigned",
    "linalg.pooling_nhwc_min_unsigned",
    "linalg.pooling_nwc_max_unsigned",
    "linalg.pooling_nwc_min_unsigned",
    "linalg.quantized_batch_matmul",
    "linalg.quantized_matmul",
]


def on_memrefs(name):
    f = next((f for f in (FMT / "src/dialects/linalg").glob("*.rs") if f'"{name}"' in f.read_text()), None)
    if not f:
        return None
    flat = " ".join(f.read_text().split())
    m = re.search(re.escape(name) + r"((?: \{[^{}]*\})?) ins\((.*?)\s*: (.*?)\) outs\((.*?)\s*: (.*?)\) ->", flat)
    if not m:
        return None
    attrs, ins, in_tys, outs, out_tys = m[1], m[2], m[3], m[4], m[5]
    def mem(ty):
        ty = re.sub(r",\s*#\w+>$", ">", ty.strip())
        return "memref<" + ty[len("tensor<"):] if ty.startswith("tensor<") else ty
    def split(s):
        out, depth, cur = [], 0, ""
        for c in s:
            depth += c in "<([{"
            depth -= c in ">)]}"
            if c == "," and depth == 0:
                out.append(cur.strip())
                cur = ""
            else:
                cur += c
        return out + [cur.strip()]
    ins_v, in_t, outs_v, out_t = split(ins), [mem(x) for x in split(in_tys)], split(outs), [mem(x) for x in split(out_tys)]
    if len(ins_v) != len(in_t) or len(outs_v) != len(out_t):
        return None
    names = [f"%i{k}" for k in range(len(in_t))] + [f"%o{k}" for k in range(len(out_t))]
    args = ", ".join(f"{n}: {ty}" for n, ty in zip(names, in_t + out_t))
    return (f"func.func @f({args}) {{\n  {name}{attrs} ins({', '.join(names[:len(in_t)])} : {', '.join(in_t)})"
            f" outs({', '.join(names[len(in_t):])} : {', '.join(out_t)})\n  return\n}}\n")


INPUTS.update({n: c for n in ON_MEMREFS if (c := on_memrefs(n))})
# a second case of an op, for what the checklist misses (`arg_attrs: set`, a group not empty,
# a property set): the case is `<op>_variant_hand`
VARIANTS = {
 "emitc.func": "emitc.func @f(%a: i32 {emitc.x}) {\n  emitc.return\n}\n",
 "ml_program.func": "ml_program.func @f(%a: i32 {ml.x}) -> (i32 {ml.y}) {\n  ml_program.return %a : i32\n}\n",
 "ml_program.subgraph": "ml_program.subgraph @f(%a: i32 {ml.x}) -> (i32 {ml.y}) {\n  ml_program.output %a : i32\n}\n",
 "shape.func": "shape.function_library @lib {\n  func @f(%a: !shape.value_shape {sh.x}) -> (!shape.shape {sh.y}) {\n    %0 = shape_of %a : !shape.value_shape -> !shape.shape\n    return %0 : !shape.shape\n  }\n} mapping {\n  test.op = @f\n}\n",
 "pdl_interp.func": "module @matcher {\n  pdl_interp.func @matcher(%root: !pdl.operation {pd.x}) {\n    pdl_interp.finalize\n  }\n}\n",
 "async.func": "async.func @f() -> (!async.token {as.x}) {\n  async.return\n}\n",
 "wasmssa.func": "wasmssa.func @f() -> (i32 {wa.x}) {\n  %c = wasmssa.const 1 : i32\n  wasmssa.return %c : i32\n}\n",
 "llvm.br": "llvm.func @f(%x: i32) -> i32 {\n  llvm.br ^bb1(%x : i32)\n^bb1(%a: i32):\n  llvm.return %a : i32\n}\n",
 "llvm.load": "llvm.func @f(%p: !llvm.ptr) -> i32 {\n  %0 = llvm.load %p atomic syncscope(\"agent\") acquire {alignment = 4 : i64} : !llvm.ptr -> i32\n  %1 = llvm.load %p dereferenceable<bytes = 8> : !llvm.ptr -> !llvm.ptr\n  llvm.return %0 : i32\n}\n",
 "llvm.store": "llvm.func @f(%p: !llvm.ptr, %x: i32) {\n  llvm.store %x, %p atomic syncscope(\"agent\") release {alignment = 4 : i64} : i32, !llvm.ptr\n  llvm.return\n}\n",
 "llvm.func": "llvm.comdat @c {\n  llvm.comdat_selector @f any\n}\nllvm.func @f() comdat(@c::@f) attributes {vscale_range = #llvm.vscale_range<minRange = 1, maxRange = 16>} {\n  llvm.return\n}\n",
 "llvm.mlir.global": "llvm.comdat @c {\n  llvm.comdat_selector @g any\n}\nllvm.mlir.global external @g(0 : i32) comdat(@c::@g) : i32\n",
 "omp.scan": "omp.declare_reduction @add_f32 : f32 init {\n^bb0(%arg: f32):\n  %0 = llvm.mlir.constant(0.0 : f32) : f32\n  omp.yield (%0 : f32)\n} combiner {\n^bb1(%arg0: f32, %arg1: f32):\n  %1 = llvm.fadd %arg0, %arg1 : f32\n  omp.yield (%1 : f32)\n}\n\nfunc.func @f(%lb: index, %ub: index, %step: index, %p: !llvm.ptr) {\n  omp.wsloop reduction(mod: inscan, @add_f32 %p -> %prv : !llvm.ptr) {\n    omp.loop_nest (%iv) : index = (%lb) to (%ub) step (%step) {\n      omp.scan exclusive(%prv : !llvm.ptr)\n      omp.yield\n    }\n  }\n  return\n}\n",
 "omp.wsloop": "omp.declare_reduction @add_f32 : f32 init {\n^bb0(%arg: f32):\n  %0 = llvm.mlir.constant(0.0 : f32) : f32\n  omp.yield (%0 : f32)\n} combiner {\n^bb1(%arg0: f32, %arg1: f32):\n  %1 = llvm.fadd %arg0, %arg1 : f32\n  omp.yield (%1 : f32)\n}\n\nfunc.func @f(%lb: index, %ub: index, %step: index, %p: !llvm.ptr) {\n  omp.wsloop order(reproducible:concurrent) reduction(@add_f32 %p -> %prv : !llvm.ptr) {\n    omp.loop_nest (%iv) : index = (%lb) to (%ub) step (%step) {\n      omp.yield\n    }\n  }\n  return\n}\n",
 "omp.parallel": "omp.declare_reduction @add_f32 : f32 init {\n^bb0(%arg: f32):\n  %0 = llvm.mlir.constant(0.0 : f32) : f32\n  omp.yield (%0 : f32)\n} combiner {\n^bb1(%arg0: f32, %arg1: f32):\n  %1 = llvm.fadd %arg0, %arg1 : f32\n  omp.yield (%1 : f32)\n}\n\nfunc.func @f(%p: !llvm.ptr) {\n  omp.parallel reduction(@add_f32 %p -> %prv : !llvm.ptr) {\n    omp.terminator\n  }\n  return\n}\n",
 "omp.target_update": "func.func @f(%p: !llvm.ptr) {\n  %m = omp.map.info var_ptr(%p : !llvm.ptr, i32) map_clauses(to) capture(ByRef) -> !llvm.ptr\n  omp.target_update depend(taskdependin -> %p : !llvm.ptr) map_entries(%m : !llvm.ptr)\n  return\n}\n",
 "omp.target_enter_data": "func.func @f(%p: !llvm.ptr) {\n  %m = omp.map.info var_ptr(%p : !llvm.ptr, i32) map_clauses(to) capture(ByRef) -> !llvm.ptr\n  omp.target_enter_data depend(taskdependin -> %p : !llvm.ptr) map_entries(%m : !llvm.ptr)\n  return\n}\n",
 "omp.target_exit_data": "func.func @f(%p: !llvm.ptr) {\n  %m = omp.map.info var_ptr(%p : !llvm.ptr, i32) map_clauses(from) capture(ByRef) -> !llvm.ptr\n  omp.target_exit_data depend(taskdependin -> %p : !llvm.ptr) map_entries(%m : !llvm.ptr)\n  return\n}\n",
 "wasmssa.block": "wasmssa.func @f() -> i32 {\n  %c = wasmssa.const 1 : i32\n  wasmssa.block(%c) : i32 : {\n  ^bb0(%a: i32):\n    wasmssa.block_return %a : i32\n  }> ^bb1\n^bb1(%r: i32):\n  wasmssa.return %r : i32\n}\n",
 "wasmssa.loop": "wasmssa.func @f() -> i32 {\n  %c = wasmssa.const 1 : i32\n  wasmssa.loop(%c) : i32 : {\n  ^bb0(%a: i32):\n    wasmssa.block_return %a : i32\n  }> ^bb1\n^bb1(%r: i32):\n  wasmssa.return %r : i32\n}\n",
}
VARIANTS.update({
 "llvm.return": "llvm.func @f(%x: i32) -> i32 {\n  llvm.return %x : i32\n}\n",
 "llvm.call": "llvm.func @g(i32, ...) -> i32\nllvm.func @f(%x: i32) -> i32 {\n  %0 = llvm.call @g(%x, %x) vararg(!llvm.func<i32 (i32, ...)>) : (i32, i32) -> i32\n  llvm.return %0 : i32\n}\n",
 "amdgpu.mfma": "func.func @f(%a: f64, %c: vector<4xf64>) -> vector<4xf64> {\n  %0 = amdgpu.mfma 16x16x4 %a * %a + %c {blocks = 1 : i32, abid = 0 : i32, cbsz = 0 : i32, negateA, negateB, negateC} blgp = none : f64, f64, vector<4xf64>\n  return %0 : vector<4xf64>\n}\n",
 "async.call": "async.func @g(%x: i32) -> !async.token {\n  async.return\n}\nfunc.func @f(%x: i32) {\n  %0 = async.call @g(%x) : (i32) -> !async.token\n  return\n}\n",
 "omp.atomic.update": "func.func @f(%p: !llvm.ptr, %x: i32) {\n  omp.atomic.update memory_order(relaxed) %p : !llvm.ptr {\n  ^bb0(%v: i32):\n    %n = llvm.add %v, %x : i32\n    omp.yield(%n : i32)\n  }\n  return\n}\n",
 "omp.loop": "func.func @f(%lb: index, %ub: index, %step: index) {\n  omp.loop order(reproducible:concurrent) {\n    omp.loop_nest (%iv) : index = (%lb) to (%ub) step (%step) {\n      omp.yield\n    }\n  }\n  return\n}\n",
 "omp.map.info": "omp.declare_mapper @m : !llvm.struct<(i32)> {\n^bb0(%p: !llvm.ptr):\n  %0 = omp.map.info var_ptr(%p : !llvm.ptr, !llvm.struct<(i32)>) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr\n  omp.declare_mapper.info map_entries(%0 : !llvm.ptr)\n}\nfunc.func @f(%p: !llvm.ptr) {\n  %0 = omp.map.info var_ptr(%p : !llvm.ptr, !llvm.struct<(i32)>) map_clauses(tofrom) capture(ByRef) mapper(@m) -> !llvm.ptr\n  return\n}\n",
 "pdl.operand": "pdl.pattern @p : benefit(1) {\n  %t = pdl.type : i32\n  %v = pdl.operand : %t\n  %root = pdl.operation \"foo.op\"(%v : !pdl.value)\n  pdl.rewrite %root with \"R\"\n}\n",
 "pdl.replace": "pdl.pattern @p : benefit(1) {\n  %root = pdl.operation \"foo.op\"\n  %v = pdl.result 0 of %root\n  %a = pdl.operation \"foo.a\"(%v : !pdl.value)\n  pdl.rewrite %root {\n    pdl.replace %root with %a\n  }\n}\n",
 "sparse_tensor.foreach": "#CSR = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : dense, d1 : compressed) }>\nfunc.func @f(%t: tensor<4x4xf32, #CSR>) {\n  sparse_tensor.foreach in %t {order = affine_map<(d0, d1) -> (d1, d0)>} : tensor<4x4xf32, #CSR> do {\n  ^bb0(%i: index, %j: index, %v: f32):\n  }\n  return\n}\n",
 "transform.match.structured.result": "module attributes {transform.with_named_sequence} {\n  transform.named_sequence @m(%op: !transform.any_op {transform.readonly}) -> !transform.any_op {\n    %0 = transform.match.structured failures(propagate) %op : (!transform.any_op) -> !transform.any_op {\n    ^bb0(%s: !transform.any_op):\n      %r = transform.match.structured.result %s[0] {any} : (!transform.any_op) -> !transform.any_op\n      transform.match.structured.yield %r : !transform.any_op\n    }\n    transform.yield %0 : !transform.any_op\n  }\n}\n",
 "transform.match.structured.input": "module attributes {transform.with_named_sequence} {\n  transform.named_sequence @m(%op: !transform.any_op {transform.readonly}) -> !transform.any_op {\n    %0 = transform.match.structured failures(propagate) %op : (!transform.any_op) -> !transform.any_op {\n    ^bb0(%s: !transform.any_op):\n      transform.match.structured.input %s[all] : !transform.any_op\n      transform.match.structured.yield %s : !transform.any_op\n    }\n    transform.yield %0 : !transform.any_op\n  }\n}\n",
 "xegpu.create_nd_tdesc": "gpu.module @m {\n  gpu.func @f(%s: memref<24x32xf32>) {\n    %0 = xegpu.create_nd_tdesc %s : memref<24x32xf32> -> !xegpu.tensor_desc<8x16xf32>\n    gpu.return\n  }\n}\n",
})
# a third case of an op, by what the checklist still misses: `<op>_variant2_hand`
OMP_RED = "omp.declare_reduction @add_f32 : f32 init {\n^bb0(%arg: f32):\n  %0 = llvm.mlir.constant(0.0 : f32) : f32\n  omp.yield (%0 : f32)\n} combiner {\n^bb1(%arg0: f32, %arg1: f32):\n  %1 = llvm.fadd %arg0, %arg1 : f32\n  omp.yield (%1 : f32)\n}\n\n"
GPU_SYNC = "func.func @f(%m: memref<?xf64>, %n: index, %s: !gpu.sparse.spmat_handle, %d: !gpu.sparse.dntensor_handle, %e: !gpu.sparse.dntensor_handle, %buf: memref<?xf64>) {{\n  {}\n  return\n}}\n"
VARIANTS2 = {
 "gpu.create_dn_tensor": GPU_SYNC.format("%0 = gpu.create_dn_tensor %m, %n : index into memref<?xf64>"),
 "gpu.destroy_dn_tensor": GPU_SYNC.format("gpu.destroy_dn_tensor %d"),
 "gpu.destroy_sp_mat": GPU_SYNC.format("gpu.destroy_sp_mat %s"),
 "gpu.spmm_buffer_size": GPU_SYNC.format("%0 = gpu.spmm_buffer_size %s, %d, %e : index into f64"),
 "gpu.spmm": GPU_SYNC.format("gpu.spmm %s, %d, %e, %buf : memref<?xf64> into f64"),
 "gpu.create_2to4_spmat": GPU_SYNC.format("%0 = gpu.create_2to4_spmat {PRUNE_AND_CHECK} %n, %n, %m : memref<?xf64>"),
 "omp.task": OMP_RED + "func.func @f(%p: !llvm.ptr) {\n  omp.task in_reduction(@add_f32 %p -> %a : !llvm.ptr) {\n    omp.terminator\n  }\n  return\n}\n",
 "omp.loop": OMP_RED + "func.func @f(%lb: index, %ub: index, %step: index, %p: !llvm.ptr) {\n  omp.loop reduction(@add_f32 %p -> %prv : !llvm.ptr) {\n    omp.loop_nest (%iv) : index = (%lb) to (%ub) step (%step) {\n      omp.yield\n    }\n  }\n  return\n}\n",
 "wasmssa.call": "wasmssa.func @g() {\n  wasmssa.return\n}\nwasmssa.func @f() {\n  wasmssa.call @g : () -> ()\n  wasmssa.return\n}\n",
 "transform.func.cast_and_call": "module attributes {transform.with_named_sequence} {\n  func.func @second(%a: tensor<4xf32>) {\n    return\n  }\n  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {\n    %0 = transform.structured.match ops{[\"func.func\"]} in %arg0 : (!transform.any_op) -> !transform.any_op\n    %1 = transform.func.cast_and_call @second before %0 : (!transform.any_op) -> !transform.any_op\n    transform.yield\n  }\n}\n",
 "transform.match.structured.result": "module attributes {transform.with_named_sequence} {\n  transform.named_sequence @m(%op: !transform.any_op {transform.readonly}) -> !transform.any_op {\n    %0 = transform.match.structured failures(propagate) %op : (!transform.any_op) -> !transform.any_op {\n    ^bb0(%s: !transform.any_op):\n      %r = transform.match.structured.result %s[0] {single} : (!transform.any_op) -> !transform.any_op\n      transform.match.structured.yield %r : !transform.any_op\n    }\n    transform.yield %0 : !transform.any_op\n  }\n}\n",
}
# a fourth case of an op, by what the checklist still misses: `<op>_variant3_hand`
VARIANTS3 = {
    'llvm.call': 'llvm.func @g(i32)\nllvm.func @f(%x: i32) {\n  llvm.call @g(%x) ["tag"(%x : i32)] : (i32) -> ()\n  llvm.return\n}\n',
    'llvm.invoke': 'llvm.func @__gxx_personality_v0(...) -> i32\nllvm.func @f(%fp: !llvm.ptr, %x: i32) attributes {personality = @__gxx_personality_v0} {\n  llvm.invoke %fp(%x) to ^bb1 unwind ^bb2(%x : i32) : !llvm.ptr, (i32) -> ()\n^bb1:\n  llvm.return\n^bb2(%a: i32):\n  %0 = llvm.landingpad cleanup : !llvm.struct<(ptr, i32)>\n  llvm.return\n}\n',
    'spirv.ImageSampleImplicitLod': 'func.func @f(%s: !spirv.sampled_image<!spirv.image<f32, Dim1D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, %c: f32) -> vector<4xf32> {\n  %0 = spirv.ImageSampleImplicitLod %s, %c ["Bias"], %c : !spirv.sampled_image<!spirv.image<f32, Dim1D, NoDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, f32, f32 -> vector<4xf32>\n  return %0 : vector<4xf32>\n}\n',
    'transform.replicate': 'module attributes {transform.with_named_sequence} {\n  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {\n    transform.replicate num(%arg0) %arg0 : !transform.any_op, !transform.any_op\n    transform.yield\n  }\n}\n',
    'pdl.apply_native_rewrite': 'pdl.pattern @p : benefit(1) {\n  %root = pdl.operation "foo.op"\n  pdl.rewrite %root {\n    pdl.apply_native_rewrite "R"(%root : !pdl.operation)\n  }\n}\n',
    'tosa.cond_if': 'func.func @f(%c: tensor<i1>) {\n  "tosa.cond_if"(%c) ({\n    "tosa.yield"() : () -> ()\n  }, {\n    "tosa.yield"() : () -> ()\n  }) : (tensor<i1>) -> ()\n  return\n}\n',
    'tosa.while_loop': 'func.func @f() {\n  "tosa.while_loop"() ({\n  ^bb0:\n    %c = "tosa.const"() <{values = dense<false> : tensor<i1>}> : () -> tensor<i1>\n    "tosa.yield"(%c) : (tensor<i1>) -> ()\n  }, {\n    "tosa.yield"() : () -> ()\n  }) : () -> ()\n  return\n}\n',
}
# a fifth case of an op, by what the checklist still misses: `<op>_variant4_hand`
OMP_ITERATED = "  %it = omp.iterator(%iv: index) = (%lb to %ub step %step) {\n    omp.yield(%p : !llvm.ptr)\n  } -> !omp.iterated<!llvm.ptr>\n"
OMP_DATA_DEPEND = "func.func @f(%lb: index, %ub: index, %step: index, %p: !llvm.ptr) {{\n" + OMP_ITERATED.replace("{", "{{").replace("}", "}}") + "  %m = omp.map.info var_ptr(%p : !llvm.ptr, i32) map_clauses({}) capture(ByRef) -> !llvm.ptr\n  {} depend(taskdependin -> %it : !omp.iterated<!llvm.ptr>) map_entries(%m : !llvm.ptr)\n  return\n}}\n"
VARIANTS4 = {
 "amdgpu.sparse_wmma": "func.func @f(%a: vector<4xf16>, %b: vector<8xf16>, %c: vector<4xf32>, %idx: vector<4xi8>) -> vector<4xf32> {\n  %0 = amdgpu.sparse_wmma 16x16x32 %a * %b + %c sparse(%idx : vector<4xi8>) {wave64} : vector<4xf16>, vector<8xf16>, vector<4xf32>\n  return %0 : vector<4xf32>\n}\n",
 "nvvm.tcgen05.mma": "llvm.func @f(%d: !llvm.ptr<6>, %a: !llvm.ptr<6>, %b: i64, %idesc: i32, %en: i1) {\n  nvvm.tcgen05.mma %d, %a, %b, %idesc, %en {kind = #nvvm.tcgen05_mma_kind<f16>, ctaGroup = #nvvm.cta_group<cta_1>, aShift} : (!llvm.ptr<6>, !llvm.ptr<6>, i64, i32, i1)\n  llvm.return\n}\n",
 "omp.taskloop.context": "func.func @f(%lb: index, %ub: index, %step: index, %g: i64) {\n  omp.taskloop.context grainsize(strict, %g: i64) {\n    omp.taskloop.wrapper {\n      omp.loop_nest (%iv) : index = (%lb) to (%ub) step (%step) {\n        omp.yield\n      }\n    }\n    omp.terminator\n  } {omp.combined}\n  return\n}\n",
 "omp.teams": "llvm.func @f(%n: i32) {\n  omp.teams dyn_groupprivate(%n : i32) {\n    omp.terminator\n  }\n  llvm.return\n}\n",
 "omp.target_enter_data": OMP_DATA_DEPEND.format("to", "omp.target_enter_data"),
 "omp.target_exit_data": OMP_DATA_DEPEND.format("from", "omp.target_exit_data"),
 "omp.target_update": OMP_DATA_DEPEND.format("to", "omp.target_update"),
 "pdl_interp.record_match": "module @matcher {\n  pdl_interp.func @matcher(%root: !pdl.operation) {\n    pdl_interp.record_match @rewriters::@success(%root : !pdl.operation) : benefit(1), generatedOps([\"foo.op\"]), loc([%root]), root(\"foo.op\") -> ^end\n  ^end:\n    pdl_interp.finalize\n  }\n  module @rewriters {\n    pdl_interp.func @success(%root: !pdl.operation) {\n      pdl_interp.finalize\n    }\n  }\n}\n",
}
# a sixth case of an op, by what the checklist still misses: `<op>_variant5_hand`
VARIANTS5 = {
    'shape.reduce': 'func.func @f(%s: !shape.shape) {\n  "shape.reduce"(%s) ({\n  ^bb0(%i: index, %e: !shape.size):\n    "shape.yield"() : () -> ()\n  }) : (!shape.shape) -> ()\n  return\n}\n',
    'sparse_tensor.iterate': '#COO = #sparse_tensor.encoding<{ map = (i, j) -> (i : compressed(nonunique), j : singleton(soa)) }>\nfunc.func @f(%sp: tensor<4x8xf32, #COO>) {\n  %l = sparse_tensor.extract_iteration_space %sp lvls = 0 : tensor<4x8xf32, #COO> -> !sparse_tensor.iter_space<#COO, lvls = 0>\n  sparse_tensor.iterate %it in %l at(%c) : !sparse_tensor.iter_space<#COO, lvls = 0> {\n  }\n  return\n}\n',
    'transform.replicate': 'module attributes {transform.with_named_sequence} {\n  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {\n    "transform.replicate"(%arg0) : (!transform.any_op) -> ()\n    transform.yield\n  }\n}\n',
    'transform.collect_matching': 'module attributes {transform.with_named_sequence} {\n  transform.named_sequence @m(%a: !transform.any_op {transform.readonly}) {\n    transform.yield\n  }\n  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {\n    "transform.collect_matching"(%arg0) <{matcher = @m}> : (!transform.any_op) -> ()\n    transform.yield\n  }\n}\n',
    'transform.alternatives': 'module attributes {transform.with_named_sequence} {\n  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {\n    %0 = transform.alternatives %arg0 : !transform.any_op -> !transform.any_op {\n    ^bb0(%a: !transform.any_op):\n      transform.yield %a : !transform.any_op\n    }\n    transform.yield\n  }\n}\n',
    'transform.match.structured.init': 'module attributes {transform.with_named_sequence} {\n  transform.named_sequence @m(%op: !transform.any_op {transform.readonly}) {\n    transform.match.structured %op : !transform.any_op {\n    ^bb0(%s: !transform.any_op):\n      "transform.match.structured.init"(%s) <{raw_position_list = array<i64: 0>}> : (!transform.any_op) -> ()\n      transform.match.structured.yield\n    }\n    transform.yield\n  }\n}\n',
}
# a seventh case of an op, by what the checklist still misses: `<op>_variant6_hand`
VARIANTS6 = {
 "omp.taskloop.context": "func.func @f(%lb: index, %ub: index, %step: index, %n: i64) {\n  omp.taskloop.context num_tasks(strict, %n: i64) {\n    omp.taskloop.wrapper {\n      omp.loop_nest (%iv) : index = (%lb) to (%ub) step (%step) {\n        omp.yield\n      }\n    }\n    omp.terminator\n  } {omp.combined}\n  return\n}\n",
 "llvm.invoke": "llvm.func @__gxx_personality_v0(...) -> i32\nllvm.func @g(!llvm.ptr, ...)\nllvm.func @f(%p: !llvm.ptr, %x: i32) attributes {personality = @__gxx_personality_v0} {\n  llvm.invoke @g(%p, %x) to ^bb1 unwind ^bb2 vararg(!llvm.func<void (ptr, ...)>) : (!llvm.ptr, i32) -> ()\n^bb1:\n  llvm.return\n^bb2:\n  %0 = llvm.landingpad cleanup : !llvm.struct<(ptr, i32)>\n  llvm.return\n}\n",
 "spirv.func": "spirv.module Logical GLSL450 {\n  spirv.func @f(%a: !spirv.ptr<f32, Function> {spirv.decoration = #spirv.decoration<RelaxedPrecision>}) \"None\" {\n    spirv.Return\n  }\n}\n",
 "wasmssa.branch_if": "wasmssa.func @f() -> i32 {\n  wasmssa.block : {\n    %a = wasmssa.const 1 : i32\n    %c = wasmssa.const 2 : i32\n    wasmssa.branch_if %c to level 0 with args(%a : i32) else ^bb1\n  ^bb1:\n    %b = wasmssa.const 3 : i32\n    wasmssa.block_return %b : i32\n  }> ^bb1\n^bb1(%r: i32):\n  wasmssa.return %r : i32\n}\n",
 "xegpu.create_nd_tdesc": "gpu.module @m {\n  gpu.func @f(%p: i64) {\n    %0 = xegpu.create_nd_tdesc %p, shape : [16, 32], strides : [32, 1] : i64 -> !xegpu.tensor_desc<8x16xf32>\n    gpu.return\n  }\n}\n",
 "ml_program.global_load_graph": "ml_program.global private mutable @g : tensor<?xi32>\nml_program.subgraph @f(%t: !ml_program.token) -> (tensor<?xi32>, !ml_program.token) {\n  %0, %t2 = ml_program.global_load_graph @g ordering(%t -> !ml_program.token) : tensor<?xi32>\n  ml_program.output %0, %t2 : tensor<?xi32>, !ml_program.token\n}\n",
}

# an eighth case of an op, by what the checklist still misses: `<op>_variant7_hand`
VARIANTS7 = {
 'wasmssa.if': 'wasmssa.func @f() -> i32 {\n  %a = wasmssa.const 1 : i32\n  %c = wasmssa.const 2 : i32\n  wasmssa.if %c(%a) : i32 : {\n  ^bb0(%x: i32):\n    wasmssa.block_return %x : i32\n  } > ^bb1\n^bb1(%r: i32):\n  wasmssa.return %r : i32\n}\n',
 'nvgpu.mma.sp.sync': 'func.func @f(%a: vector<4x1xf32>, %b: vector<4x1xf32>, %c: vector<2x2xf32>, %s: vector<2xi16>) -> vector<2x2xf32> {\n  %0 = nvgpu.mma.sp.sync (%a, %b, %c) metadata (%s) {mmaShape = [16, 8, 16], tf32Enabled} : (vector<4x1xf32>, vector<4x1xf32>, vector<2x2xf32>) -> vector<2x2xf32>\n  return %0 : vector<2x2xf32>\n}\n',
 'omp.teams': 'llvm.func @f(%n: i32) {\n  omp.teams dyn_groupprivate(cgroup, fallback(null), %n : i32) {\n    omp.terminator\n  }\n  llvm.return\n}\n',
 'spirv.ImageWrite': 'spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, StorageImageWriteWithoutFormat], []> {\n  spirv.func @f(%img: !spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NoSampler, Rgba8>, %c: vector<2xsi32>, %t: vector<4xf32>) "None" {\n    spirv.ImageWrite %img, %c, %t ["Nontemporal"] : !spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NoSampler, Rgba8>, vector<2xsi32>, vector<4xf32>\n    spirv.Return\n  }\n}\n',
 'spirv.ImageRead': 'spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, StorageImageReadWithoutFormat], []> {\n  spirv.func @f(%img: !spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NoSampler, Rgba8>, %c: vector<2xsi32>) "None" {\n    %0 = spirv.ImageRead %img, %c ["Nontemporal"] : !spirv.image<f32, Dim2D, NoDepth, NonArrayed, SingleSampled, NoSampler, Rgba8>, vector<2xsi32> -> vector<4xf32>\n    spirv.Return\n  }\n}\n',
 'spirv.ImageSampleProjDrefImplicitLod': 'spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader], []> {\n  spirv.func @f(%si: !spirv.sampled_image<!spirv.image<f32, Dim2D, IsDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, %p: vector<4xf32>, %d: f32) "None" {\n    %0 = spirv.ImageSampleProjDrefImplicitLod %si, %p, %d ["Bias"], %d : !spirv.sampled_image<!spirv.image<f32, Dim2D, IsDepth, NonArrayed, SingleSampled, NeedSampler, Rgba8>>, vector<4xf32>, f32, f32 -> f32\n    spirv.Return\n  }\n}\n',
 'spirv.ARM.Graph': 'spirv.module Logical Vulkan requires #spirv.vce<v1.6, [VulkanMemoryModel, Shader, Int8, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph]> {\n  spirv.ARM.Graph @g(%arg0: !spirv.arm.tensor<1xi8>) -> (!spirv.arm.tensor<1xi8>) attributes {entry_point = true} {\n    spirv.ARM.GraphOutputs %arg0 : !spirv.arm.tensor<1xi8>\n  }\n}\n',
 'nvvm.tcgen05.mma.sp': 'llvm.func @f(%d: !llvm.ptr<6>, %a: !llvm.ptr<6>, %b: i64, %idesc: i32, %en: i1, %sp: !llvm.ptr<6>) {\n  nvvm.tcgen05.mma.sp %d, %a, %b, %idesc, %en, %sp {kind = #nvvm.tcgen05_mma_kind<f16>, ctaGroup = #nvvm.cta_group<cta_1>, aShift} : (!llvm.ptr<6>, !llvm.ptr<6>, i64, i32, i1, !llvm.ptr<6>)\n  llvm.return\n}\n',
 'omp.target': 'omp.declare_reduction @add_f32 : f32 init {\n^bb0(%arg: f32):\n  %0 = llvm.mlir.constant(0.0 : f32) : f32\n  omp.yield (%0 : f32)\n} combiner {\n^bb1(%arg0: f32, %arg1: f32):\n  %1 = llvm.fadd %arg0, %arg1 : f32\n  omp.yield (%1 : f32)\n}\nfunc.func @f(%p: !llvm.ptr) {\n  omp.target kernel_type(generic) in_reduction(byref @add_f32 %p -> %a : !llvm.ptr) {\n    omp.terminator\n  }\n  return\n}\n',
 'pdl_interp.record_match': 'module @matcher {\n  pdl_interp.func @matcher(%root: !pdl.operation) {\n    pdl_interp.apply_constraint "C"(%root : !pdl.operation) -> ^bb1, ^bb2\n  ^bb1:\n    pdl_interp.record_match @rewriters::@success : benefit(1), loc([]), root("foo.op") -> ^bb2\n  ^bb2:\n    pdl_interp.finalize\n  }\n  module @rewriters {\n    pdl_interp.func @success() {\n      pdl_interp.finalize\n    }\n  }\n}\n',
 'pdl_interp.apply_constraint': 'pdl_interp.func @matcher(%root: !pdl.operation) {\n  "pdl_interp.apply_constraint"() [^bb1, ^bb1] <{name = "C"}> : () -> ()\n^bb1:\n  pdl_interp.finalize\n}\n',
 'sparse_tensor.coiterate': '#COO = #sparse_tensor.encoding<{map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton)}>\nfunc.func @f(%sp1 : !sparse_tensor.iter_space<#COO, lvls = 0>, %sp2 : !sparse_tensor.iter_space<#COO, lvls = 1>) {\n  sparse_tensor.coiterate (%sp1, %sp2) at (%coord) : (!sparse_tensor.iter_space<#COO, lvls = 0>, !sparse_tensor.iter_space<#COO, lvls = 1>)\n  case %it1, _ {\n    "sparse_tensor.yield"() : () -> ()\n  }\n  return\n}\n',
 'sparse_tensor.disassemble': '#D = #sparse_tensor.encoding<{ map = (d0) -> (d0 : dense) }>\nfunc.func @f(%t: tensor<4xf64, #D>, %v: tensor<4xf64>) -> tensor<4xf64> {\n  %rv, %vl = "sparse_tensor.disassemble"(%t, %v) : (tensor<4xf64, #D>, tensor<4xf64>) -> (tensor<4xf64>, index)\n  return %rv : tensor<4xf64>\n}\n',
 'gpu.spmm_buffer_size': 'func.func @f(%s: !gpu.sparse.spmat_handle, %d: !gpu.sparse.dntensor_handle) {\n  "gpu.spmm_buffer_size"(%s, %d, %d) <{computeType = f64, modeA = #gpu<mat_transpose_mode NON_TRANSPOSE>, modeB = #gpu<mat_transpose_mode NON_TRANSPOSE>, operandSegmentSizes = array<i32: 0, 1, 1, 1>, resultSegmentSizes = array<i32: 0, 0>}> : (!gpu.sparse.spmat_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle) -> ()\n  return\n}\n',
}

def op_files():
    out = {}
    for f in sorted((FMT / "src/dialects").rglob("*.rs")):
        if f.name.startswith("_") or f.name == "mod.rs":
            continue
        t = f.read_text()
        if str(f.relative_to(Path(__file__).parents[2])) in BUSY:
            continue
        for m in re.finditer(r'#\[mlir::op\(\s*"([^"]+)"', t):
            out[m[1]] = f
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--only", action="append")
    opts = ap.parse_args()
    files = op_files()
    wrote, refused = 0, {}
    for name, text, suffix in [(n, x, "") for n, x in INPUTS.items()] + [(n, x, "_variant") for n, x in VARIANTS.items()] + [(n, x, "_variant2") for n, x in VARIANTS2.items()] + [(n, x, "_variant3") for n, x in VARIANTS3.items()] + [(n, x, "_variant4") for n, x in VARIANTS4.items()] + [(n, x, "_variant5") for n, x in VARIANTS5.items()] + [(n, x, "_variant6") for n, x in VARIANTS6.items()] + [(n, x, "_variant7") for n, x in VARIANTS7.items()]:
        if name not in files or (opts.only and name not in opts.only):
            continue
        rc, custom, err = run([], text)
        rc2, generic, err2 = run(["--mlir-print-op-generic"], text) if rc == 0 else (1, "", err)
        if rc or rc2 or f'"{name}"' not in generic:
            refused[name] = err or err2 or "the op is not in it"
            continue
        base = re.sub(r"\W", "_", name.split(".", 1)[1]).lower()
        base = "op_" + base if base[0].isdigit() else base
        if name in ON_MEMREFS:
            base += "_memref"
        base += suffix
        f = files[name]
        old = f.read_text()
        if f"{base}_hand" in old:
            continue
        if "mlir_cases!" in old:
            f.write_text(vc.insert(old, [(text, custom, generic)], f"{base}_hand"))
        else:
            f.write_text(old.rstrip("\n") + "\n\n" + tests_block([("accept", f"{base}_hand", text, custom, generic)]))
        wrote += 1
    for name, why in refused.items():
        print(f"refused {name}: {why}")
    print(f"{wrote} cases written, {len(refused)} inputs refused")


if __name__ == "__main__":
    main()
