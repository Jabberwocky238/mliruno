//! The `x86` dialect, as upstream's `X86.td` define it.

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]

use mlirformat::mlir;
use mlirformat::Attribute;
use mlirformat::BlockId;
use mlirformat::RegionId;
use mlirformat::Str;
use mlirformat::Type;
use mlirformat::ValueId;
use mlirformat::__Vec as Vec;

mod amx_tile_load;
pub use amx_tile_load::*;
mod amx_tile_mulf;
pub use amx_tile_mulf::*;
mod amx_tile_muli;
pub use amx_tile_muli::*;
mod amx_tile_store;
pub use amx_tile_store::*;
mod amx_tile_zero;
pub use amx_tile_zero::*;
mod avx10_dot_i8;
pub use avx10_dot_i8::*;
mod avx512_cvt_packed_f32_to_bf16;
pub use avx512_cvt_packed_f32_to_bf16::*;
mod avx512_dot;
pub use avx512_dot::*;
mod avx512_mask_compress;
pub use avx512_mask_compress::*;
mod avx512_mask_rndscale;
pub use avx512_mask_rndscale::*;
mod avx512_mask_scalef;
pub use avx512_mask_scalef::*;
mod avx512_vp2intersect;
pub use avx512_vp2intersect::*;
mod avx_bcst_to_f32_packed;
pub use avx_bcst_to_f32_packed::*;
mod avx_cvt_packed_even_indexed_to_f32;
pub use avx_cvt_packed_even_indexed_to_f32::*;
mod avx_cvt_packed_odd_indexed_to_f32;
pub use avx_cvt_packed_odd_indexed_to_f32::*;
mod avx_dot_i8;
pub use avx_dot_i8::*;
mod avx_intr_dot;
pub use avx_intr_dot::*;
mod avx_rsqrt;
pub use avx_rsqrt::*;
mod _verify;
pub(crate) use _verify::X86 as Rules;

/// The `x86` dialect.
#[mlircontext::dialect(
    "x86",
    ops = [
        AVX10DotInt8Op<'a>,
        BcstToPackedF32Op<'a>,
        CvtPackedEvenIndexedToF32Op<'a>,
        CvtPackedF32ToBF16Op<'a>,
        CvtPackedOddIndexedToF32Op<'a>,
        DotBF16Op<'a>,
        DotInt8Op<'a>,
        DotOp<'a>,
        MaskCompressOp<'a>,
        MaskRndScaleOp<'a>,
        MaskScaleFOp<'a>,
        RsqrtOp<'a>,
        TileLoadOp<'a>,
        TileMulFOp<'a>,
        TileMulIOp<'a>,
        TileStoreOp<'a>,
        TileZeroOp<'a>,
        Vp2IntersectOp<'a>,
    ]
)]
#[derive(mlir::Ops)]
pub enum X86Dialect<'a> {}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept x86_combined_0 {
            input: r#"func.func @do_not_fold_tiles(%arg0: memref<2x32x32xbf16>, %arg1: memref<2x16x32xbf16>) -> memref<16x32xf32> {
  %c1 = arith.constant 1 : index
  %c0 = arith.constant 0 : index
  %c2 = arith.constant 2 : index
  %c16 = arith.constant 16 : index
  %alloca = memref.alloca() : memref<16x32xf32>
  %0 = x86.amx.tile_zero : !x86.amx.tile<16x16xf32>
  %1 = x86.amx.tile_zero : !x86.amx.tile<16x16xf32>
  %2:2 = scf.for %arg2 = %c0 to %c2 step %c1 iter_args(%arg3 = %0, %arg4 = %1) -> (!x86.amx.tile<16x16xf32>, !x86.amx.tile<16x16xf32>) {
    %3 = x86.amx.tile_load %arg0[%arg2, %c0, %c0] : memref<2x32x32xbf16> into !x86.amx.tile<16x32xbf16>
    %4 = x86.amx.tile_load %arg0[%arg2, %c16, %c0] : memref<2x32x32xbf16> into !x86.amx.tile<16x32xbf16>
    %5 = x86.amx.tile_load %arg1[%arg2, %c0, %c0] : memref<2x16x32xbf16> into !x86.amx.tile<16x32xbf16>
    %6 = x86.amx.tile_load %arg1[%arg2, %c0, %c0] : memref<2x16x32xbf16> into !x86.amx.tile<16x32xbf16>
    %7 = x86.amx.tile_mulf %3, %5, %arg3 : !x86.amx.tile<16x32xbf16>, !x86.amx.tile<16x32xbf16>, !x86.amx.tile<16x16xf32>
    %8 = x86.amx.tile_mulf %4, %6, %arg4 : !x86.amx.tile<16x32xbf16>, !x86.amx.tile<16x32xbf16>, !x86.amx.tile<16x16xf32>
    scf.yield %7, %8 : !x86.amx.tile<16x16xf32>, !x86.amx.tile<16x16xf32>
  }
  x86.amx.tile_store %alloca[%c0, %c0], %2#0 : memref<16x32xf32>, !x86.amx.tile<16x16xf32>
  x86.amx.tile_store %alloca[%c0, %c16], %2#1 : memref<16x32xf32>, !x86.amx.tile<16x16xf32>
  return %alloca : memref<16x32xf32>
}
"#,
            custom: r#"module {
  func.func @do_not_fold_tiles(%arg0: memref<2x32x32xbf16>, %arg1: memref<2x16x32xbf16>) -> memref<16x32xf32> {
    %c1 = arith.constant 1 : index
    %c0 = arith.constant 0 : index
    %c2 = arith.constant 2 : index
    %c16 = arith.constant 16 : index
    %alloca = memref.alloca() : memref<16x32xf32>
    %0 = x86.amx.tile_zero : !x86.amx.tile<16x16xf32>
    %1 = x86.amx.tile_zero : !x86.amx.tile<16x16xf32>
    %2:2 = scf.for %arg2 = %c0 to %c2 step %c1 iter_args(%arg3 = %0, %arg4 = %1) -> (!x86.amx.tile<16x16xf32>, !x86.amx.tile<16x16xf32>) {
      %3 = x86.amx.tile_load %arg0[%arg2, %c0, %c0] : memref<2x32x32xbf16> into !x86.amx.tile<16x32xbf16>
      %4 = x86.amx.tile_load %arg0[%arg2, %c16, %c0] : memref<2x32x32xbf16> into !x86.amx.tile<16x32xbf16>
      %5 = x86.amx.tile_load %arg1[%arg2, %c0, %c0] : memref<2x16x32xbf16> into !x86.amx.tile<16x32xbf16>
      %6 = x86.amx.tile_load %arg1[%arg2, %c0, %c0] : memref<2x16x32xbf16> into !x86.amx.tile<16x32xbf16>
      %7 = x86.amx.tile_mulf %3, %5, %arg3 : !x86.amx.tile<16x32xbf16>, !x86.amx.tile<16x32xbf16>, !x86.amx.tile<16x16xf32>
      %8 = x86.amx.tile_mulf %4, %6, %arg4 : !x86.amx.tile<16x32xbf16>, !x86.amx.tile<16x32xbf16>, !x86.amx.tile<16x16xf32>
      scf.yield %7, %8 : !x86.amx.tile<16x16xf32>, !x86.amx.tile<16x16xf32>
    }
    x86.amx.tile_store %alloca[%c0, %c0], %2#0 : memref<16x32xf32>, !x86.amx.tile<16x16xf32>
    x86.amx.tile_store %alloca[%c0, %c16], %2#1 : memref<16x32xf32>, !x86.amx.tile<16x16xf32>
    return %alloca : memref<16x32xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<2x32x32xbf16>, memref<2x16x32xbf16>) -> memref<16x32xf32>, sym_name = "do_not_fold_tiles"}> ({
  ^bb0(%arg0: memref<2x32x32xbf16>, %arg1: memref<2x16x32xbf16>):
    %0 = "arith.constant"() <{value = 1 : index}> : () -> index
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "arith.constant"() <{value = 2 : index}> : () -> index
    %3 = "arith.constant"() <{value = 16 : index}> : () -> index
    %4 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<16x32xf32>
    %5 = "x86.amx.tile_zero"() : () -> !x86.amx.tile<16x16xf32>
    %6 = "x86.amx.tile_zero"() : () -> !x86.amx.tile<16x16xf32>
    %7:2 = "scf.for"(%1, %2, %0, %5, %6) ({
    ^bb0(%arg2: index, %arg3: !x86.amx.tile<16x16xf32>, %arg4: !x86.amx.tile<16x16xf32>):
      %8 = "x86.amx.tile_load"(%arg0, %arg2, %1, %1) <{operandSegmentSizes = array<i32: 1, 3, 0>}> : (memref<2x32x32xbf16>, index, index, index) -> !x86.amx.tile<16x32xbf16>
      %9 = "x86.amx.tile_load"(%arg0, %arg2, %3, %1) <{operandSegmentSizes = array<i32: 1, 3, 0>}> : (memref<2x32x32xbf16>, index, index, index) -> !x86.amx.tile<16x32xbf16>
      %10 = "x86.amx.tile_load"(%arg1, %arg2, %1, %1) <{operandSegmentSizes = array<i32: 1, 3, 0>}> : (memref<2x16x32xbf16>, index, index, index) -> !x86.amx.tile<16x32xbf16>
      %11 = "x86.amx.tile_load"(%arg1, %arg2, %1, %1) <{operandSegmentSizes = array<i32: 1, 3, 0>}> : (memref<2x16x32xbf16>, index, index, index) -> !x86.amx.tile<16x32xbf16>
      %12 = "x86.amx.tile_mulf"(%8, %10, %arg3) : (!x86.amx.tile<16x32xbf16>, !x86.amx.tile<16x32xbf16>, !x86.amx.tile<16x16xf32>) -> !x86.amx.tile<16x16xf32>
      %13 = "x86.amx.tile_mulf"(%9, %11, %arg4) : (!x86.amx.tile<16x32xbf16>, !x86.amx.tile<16x32xbf16>, !x86.amx.tile<16x16xf32>) -> !x86.amx.tile<16x16xf32>
      "scf.yield"(%12, %13) : (!x86.amx.tile<16x16xf32>, !x86.amx.tile<16x16xf32>) -> ()
    }) : (index, index, index, !x86.amx.tile<16x16xf32>, !x86.amx.tile<16x16xf32>) -> (!x86.amx.tile<16x16xf32>, !x86.amx.tile<16x16xf32>)
    "x86.amx.tile_store"(%4, %1, %1, %7#0) <{operandSegmentSizes = array<i32: 1, 2, 1, 0>}> : (memref<16x32xf32>, index, index, !x86.amx.tile<16x16xf32>) -> ()
    "x86.amx.tile_store"(%4, %1, %3, %7#1) <{operandSegmentSizes = array<i32: 1, 2, 1, 0>}> : (memref<16x32xf32>, index, index, !x86.amx.tile<16x16xf32>) -> ()
    "func.return"(%4) : (memref<16x32xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept x86_combined_1 {
            input: r#"!vec = vector<8xf32>
!memrefA = memref<1x1x1xbf16>
!memrefB = memref<1x8x2xbf16>

func.func @negative_fma_operand_has_multiple_consumer(
  %arg0: !memrefA, %arg1: !memrefA, %arg2: !memrefB,
  %arg3: !memrefA, %arg4: !memrefB, %arg5: !vec) -> !vec
{
  %0 = x86.avx.bcst_to_f32.packed %arg0 : !memrefA -> !vec
  %1 = x86.avx.cvt.packed.odd.indexed_to_f32 %arg2 : !memrefB -> !vec
  %2 = vector.fma %0, %1, %arg5 : !vec
  %3 = x86.avx.bcst_to_f32.packed %arg1 : !memrefA -> !vec
  %4 = x86.avx.cvt.packed.even.indexed_to_f32 %arg2 : !memrefB -> !vec
  %5 = vector.fma %3, %4, %2 : !vec
  %7 = x86.avx.cvt.packed.odd.indexed_to_f32 %arg4 : !memrefB -> !vec
  %8 = vector.fma %3, %7, %arg5 : !vec
  %9 = x86.avx.bcst_to_f32.packed %arg3 : !memrefA -> !vec
  %10 = x86.avx.cvt.packed.even.indexed_to_f32 %arg4 : !memrefB -> !vec
  %11 = vector.fma %9, %10, %8 : !vec
  %12 = vector.fma %5, %11, %arg5 : !vec
  return %12 : !vec
}


module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    transform.apply_patterns to %0 {
      transform.apply_patterns.x86.shuffle_vector_fma_ops
    } : !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module {
  func.func @negative_fma_operand_has_multiple_consumer(%arg0: memref<1x1x1xbf16>, %arg1: memref<1x1x1xbf16>, %arg2: memref<1x8x2xbf16>, %arg3: memref<1x1x1xbf16>, %arg4: memref<1x8x2xbf16>, %arg5: vector<8xf32>) -> vector<8xf32> {
    %0 = x86.avx.bcst_to_f32.packed %arg0 : memref<1x1x1xbf16> -> vector<8xf32>
    %1 = x86.avx.cvt.packed.odd.indexed_to_f32 %arg2 : memref<1x8x2xbf16> -> vector<8xf32>
    %2 = vector.fma %0, %1, %arg5 : vector<8xf32>
    %3 = x86.avx.bcst_to_f32.packed %arg1 : memref<1x1x1xbf16> -> vector<8xf32>
    %4 = x86.avx.cvt.packed.even.indexed_to_f32 %arg2 : memref<1x8x2xbf16> -> vector<8xf32>
    %5 = vector.fma %3, %4, %2 : vector<8xf32>
    %6 = x86.avx.cvt.packed.odd.indexed_to_f32 %arg4 : memref<1x8x2xbf16> -> vector<8xf32>
    %7 = vector.fma %3, %6, %arg5 : vector<8xf32>
    %8 = x86.avx.bcst_to_f32.packed %arg3 : memref<1x1x1xbf16> -> vector<8xf32>
    %9 = x86.avx.cvt.packed.even.indexed_to_f32 %arg4 : memref<1x8x2xbf16> -> vector<8xf32>
    %10 = vector.fma %8, %9, %7 : vector<8xf32>
    %11 = vector.fma %5, %10, %arg5 : vector<8xf32>
    return %11 : vector<8xf32>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      transform.apply_patterns to %0 {
        transform.apply_patterns.x86.shuffle_vector_fma_ops
      } : !transform.any_op
      transform.yield 
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<1x1x1xbf16>, memref<1x1x1xbf16>, memref<1x8x2xbf16>, memref<1x1x1xbf16>, memref<1x8x2xbf16>, vector<8xf32>) -> vector<8xf32>, sym_name = "negative_fma_operand_has_multiple_consumer"}> ({
  ^bb0(%arg1: memref<1x1x1xbf16>, %arg2: memref<1x1x1xbf16>, %arg3: memref<1x8x2xbf16>, %arg4: memref<1x1x1xbf16>, %arg5: memref<1x8x2xbf16>, %arg6: vector<8xf32>):
    %1 = "x86.avx.bcst_to_f32.packed"(%arg1) : (memref<1x1x1xbf16>) -> vector<8xf32>
    %2 = "x86.avx.cvt.packed.odd.indexed_to_f32"(%arg3) : (memref<1x8x2xbf16>) -> vector<8xf32>
    %3 = "vector.fma"(%1, %2, %arg6) : (vector<8xf32>, vector<8xf32>, vector<8xf32>) -> vector<8xf32>
    %4 = "x86.avx.bcst_to_f32.packed"(%arg2) : (memref<1x1x1xbf16>) -> vector<8xf32>
    %5 = "x86.avx.cvt.packed.even.indexed_to_f32"(%arg3) : (memref<1x8x2xbf16>) -> vector<8xf32>
    %6 = "vector.fma"(%4, %5, %3) : (vector<8xf32>, vector<8xf32>, vector<8xf32>) -> vector<8xf32>
    %7 = "x86.avx.cvt.packed.odd.indexed_to_f32"(%arg5) : (memref<1x8x2xbf16>) -> vector<8xf32>
    %8 = "vector.fma"(%4, %7, %arg6) : (vector<8xf32>, vector<8xf32>, vector<8xf32>) -> vector<8xf32>
    %9 = "x86.avx.bcst_to_f32.packed"(%arg4) : (memref<1x1x1xbf16>) -> vector<8xf32>
    %10 = "x86.avx.cvt.packed.even.indexed_to_f32"(%arg5) : (memref<1x8x2xbf16>) -> vector<8xf32>
    %11 = "vector.fma"(%9, %10, %8) : (vector<8xf32>, vector<8xf32>, vector<8xf32>) -> vector<8xf32>
    %12 = "vector.fma"(%6, %11, %arg6) : (vector<8xf32>, vector<8xf32>, vector<8xf32>) -> vector<8xf32>
    "func.return"(%12) : (vector<8xf32>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
      "transform.apply_patterns"(%0) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
        "transform.apply_patterns.x86.shuffle_vector_fma_ops"() : () -> ()
      }) : (!transform.any_op) -> ()
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
        accept x86_combined_2 {
            input: r#"!vec = vector<8xf32>
!memrefA = memref<1x1x1xbf16>
!memrefB = memref<1x8x2xbf16>

func.func @negative_fma_has_multiple_consumer(
  %arg0: !memrefA, %arg1: !memrefA, %arg2: !memrefB, %arg3: !memrefA,
  %arg4: !memrefA, %arg5: !memrefB, %arg6: !vec) -> !vec
{
  %0 = x86.avx.bcst_to_f32.packed %arg0 : !memrefA -> !vec
  %1 = x86.avx.cvt.packed.odd.indexed_to_f32 %arg2 : !memrefB -> !vec
  %2 = vector.fma %0, %1, %arg6 : !vec
  %3 = x86.avx.bcst_to_f32.packed %arg1 : !memrefA -> !vec
  %4 = x86.avx.cvt.packed.even.indexed_to_f32 %arg2 : !memrefB -> !vec
  %5 = vector.fma %3, %4, %2 : !vec
  %6 = x86.avx.bcst_to_f32.packed %arg3 : !memrefA -> !vec
  %7 = x86.avx.cvt.packed.odd.indexed_to_f32 %arg5 : !memrefB -> !vec
  %8 = vector.fma %6, %7, %5 : !vec
  %9 = x86.avx.bcst_to_f32.packed %arg4 : !memrefA -> !vec
  %10 = x86.avx.cvt.packed.even.indexed_to_f32 %arg5 : !memrefB -> !vec
  %11 = vector.fma %9, %10, %8 : !vec
  %12 = vector.fma %5, %11, %arg6 : !vec
  return %12 : !vec
}


module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    transform.apply_patterns to %0 {
      transform.apply_patterns.x86.shuffle_vector_fma_ops
    } : !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module {
  func.func @negative_fma_has_multiple_consumer(%arg0: memref<1x1x1xbf16>, %arg1: memref<1x1x1xbf16>, %arg2: memref<1x8x2xbf16>, %arg3: memref<1x1x1xbf16>, %arg4: memref<1x1x1xbf16>, %arg5: memref<1x8x2xbf16>, %arg6: vector<8xf32>) -> vector<8xf32> {
    %0 = x86.avx.bcst_to_f32.packed %arg0 : memref<1x1x1xbf16> -> vector<8xf32>
    %1 = x86.avx.cvt.packed.odd.indexed_to_f32 %arg2 : memref<1x8x2xbf16> -> vector<8xf32>
    %2 = vector.fma %0, %1, %arg6 : vector<8xf32>
    %3 = x86.avx.bcst_to_f32.packed %arg1 : memref<1x1x1xbf16> -> vector<8xf32>
    %4 = x86.avx.cvt.packed.even.indexed_to_f32 %arg2 : memref<1x8x2xbf16> -> vector<8xf32>
    %5 = vector.fma %3, %4, %2 : vector<8xf32>
    %6 = x86.avx.bcst_to_f32.packed %arg3 : memref<1x1x1xbf16> -> vector<8xf32>
    %7 = x86.avx.cvt.packed.odd.indexed_to_f32 %arg5 : memref<1x8x2xbf16> -> vector<8xf32>
    %8 = vector.fma %6, %7, %5 : vector<8xf32>
    %9 = x86.avx.bcst_to_f32.packed %arg4 : memref<1x1x1xbf16> -> vector<8xf32>
    %10 = x86.avx.cvt.packed.even.indexed_to_f32 %arg5 : memref<1x8x2xbf16> -> vector<8xf32>
    %11 = vector.fma %9, %10, %8 : vector<8xf32>
    %12 = vector.fma %5, %11, %arg6 : vector<8xf32>
    return %12 : vector<8xf32>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      transform.apply_patterns to %0 {
        transform.apply_patterns.x86.shuffle_vector_fma_ops
      } : !transform.any_op
      transform.yield 
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<1x1x1xbf16>, memref<1x1x1xbf16>, memref<1x8x2xbf16>, memref<1x1x1xbf16>, memref<1x1x1xbf16>, memref<1x8x2xbf16>, vector<8xf32>) -> vector<8xf32>, sym_name = "negative_fma_has_multiple_consumer"}> ({
  ^bb0(%arg1: memref<1x1x1xbf16>, %arg2: memref<1x1x1xbf16>, %arg3: memref<1x8x2xbf16>, %arg4: memref<1x1x1xbf16>, %arg5: memref<1x1x1xbf16>, %arg6: memref<1x8x2xbf16>, %arg7: vector<8xf32>):
    %1 = "x86.avx.bcst_to_f32.packed"(%arg1) : (memref<1x1x1xbf16>) -> vector<8xf32>
    %2 = "x86.avx.cvt.packed.odd.indexed_to_f32"(%arg3) : (memref<1x8x2xbf16>) -> vector<8xf32>
    %3 = "vector.fma"(%1, %2, %arg7) : (vector<8xf32>, vector<8xf32>, vector<8xf32>) -> vector<8xf32>
    %4 = "x86.avx.bcst_to_f32.packed"(%arg2) : (memref<1x1x1xbf16>) -> vector<8xf32>
    %5 = "x86.avx.cvt.packed.even.indexed_to_f32"(%arg3) : (memref<1x8x2xbf16>) -> vector<8xf32>
    %6 = "vector.fma"(%4, %5, %3) : (vector<8xf32>, vector<8xf32>, vector<8xf32>) -> vector<8xf32>
    %7 = "x86.avx.bcst_to_f32.packed"(%arg4) : (memref<1x1x1xbf16>) -> vector<8xf32>
    %8 = "x86.avx.cvt.packed.odd.indexed_to_f32"(%arg6) : (memref<1x8x2xbf16>) -> vector<8xf32>
    %9 = "vector.fma"(%7, %8, %6) : (vector<8xf32>, vector<8xf32>, vector<8xf32>) -> vector<8xf32>
    %10 = "x86.avx.bcst_to_f32.packed"(%arg5) : (memref<1x1x1xbf16>) -> vector<8xf32>
    %11 = "x86.avx.cvt.packed.even.indexed_to_f32"(%arg6) : (memref<1x8x2xbf16>) -> vector<8xf32>
    %12 = "vector.fma"(%10, %11, %9) : (vector<8xf32>, vector<8xf32>, vector<8xf32>) -> vector<8xf32>
    %13 = "vector.fma"(%6, %12, %arg7) : (vector<8xf32>, vector<8xf32>, vector<8xf32>) -> vector<8xf32>
    "func.return"(%13) : (vector<8xf32>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
      "transform.apply_patterns"(%0) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
        "transform.apply_patterns.x86.shuffle_vector_fma_ops"() : () -> ()
      }) : (!transform.any_op) -> ()
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
        accept x86_dialect_cover_0 {
            input: r#"func.func @avx512_mask_rndscale(%a: vector<16xf32>, %b: vector<8xf64>, %i32: i32, %i16: i16, %i8: i8)
  -> (vector<16xf32>, vector<8xf64>)
{
  %0 = x86.avx512.mask.rndscale %a, %i32, %a, %i16, %i32 : vector<16xf32>
  %1 = x86.avx512.mask.rndscale %b, %i32, %b, %i8, %i32 : vector<8xf64>
  return %0, %1: vector<16xf32>, vector<8xf64>
}

func.func @avx512_scalef(%a: vector<16xf32>, %b: vector<8xf64>, %i32: i32, %i16: i16, %i8: i8)
  -> (vector<16xf32>, vector<8xf64>)
{
  %0 = x86.avx512.mask.scalef %a, %a, %a, %i16, %i32: vector<16xf32>
  %1 = x86.avx512.mask.scalef %b, %b, %b, %i8, %i32 : vector<8xf64>
  return %0, %1: vector<16xf32>, vector<8xf64>
}

func.func @avx512_vp2intersect(%a: vector<16xi32>, %b: vector<8xi64>)
  -> (vector<16xi1>, vector<16xi1>, vector<8xi1>, vector<8xi1>)
{
  %0, %1 = x86.avx512.vp2intersect %a, %a : vector<16xi32>
  %2, %3 = x86.avx512.vp2intersect %b, %b : vector<8xi64>
  return %0, %1, %2, %3 : vector<16xi1>, vector<16xi1>, vector<8xi1>, vector<8xi1>
}

func.func @avx512_mask_compress(%k1: vector<16xi1>, %a1: vector<16xf32>,
                           %k2: vector<8xi1>, %a2: vector<8xi64>)
  -> (vector<16xf32>, vector<16xf32>, vector<8xi64>)
{
  %0 = x86.avx512.mask.compress %k1, %a1 : vector<16xf32>
  %1 = x86.avx512.mask.compress %k1, %a1 {constant_src = dense<5.0> : vector<16xf32>} : vector<16xf32>
  %2 = x86.avx512.mask.compress %k2, %a2, %a2 : vector<8xi64>, vector<8xi64>
  return %0, %1, %2 : vector<16xf32>, vector<16xf32>, vector<8xi64>
}

func.func @avx512bf16_dot_128(%src: vector<4xf32>, %a: vector<8xbf16>,
  %b: vector<8xbf16>) -> (vector<4xf32>)
{
  %0 = x86.avx512.dot %src, %a, %b : vector<8xbf16> -> vector<4xf32>
  return %0 : vector<4xf32>
}

func.func @avx512bf16_dot_256(%src: vector<8xf32>, %a: vector<16xbf16>,
  %b: vector<16xbf16>) -> (vector<8xf32>)
{
  %0 = x86.avx512.dot %src, %a, %b : vector<16xbf16> -> vector<8xf32>
  return %0 : vector<8xf32>
}

func.func @avx512bf16_dot_512(%src: vector<16xf32>, %a: vector<32xbf16>,
  %b: vector<32xbf16>) -> (vector<16xf32>)
{
  %0 = x86.avx512.dot %src, %a, %b : vector<32xbf16> -> vector<16xf32>
  return %0 : vector<16xf32>
}

func.func @avx512bf16_cvt_packed_f32_to_bf16_256(
  %a: vector<8xf32>) -> (vector<8xbf16>)
{
  %0 = x86.avx512.cvt.packed.f32_to_bf16 %a : vector<8xf32> -> vector<8xbf16>
  return %0 : vector<8xbf16>
}

func.func @avx512bf16_cvt_packed_f32_to_bf16_512(
  %a: vector<16xf32>) -> (vector<16xbf16>)
{
  %0 = x86.avx512.cvt.packed.f32_to_bf16 %a : vector<16xf32> -> vector<16xbf16>
  return %0 : vector<16xbf16>
}

func.func @avx10_dot_i8_512(%w: vector<16xi32>, %a: vector<64xi8>,
    %b: vector<64xi8>) -> vector<16xi32> {
  %0 = x86.avx10.dot.i8 %w, %a, %b : vector<64xi8> -> vector<16xi32>
  return %0 : vector<16xi32>
}

func.func @avxbf16_cvt_packed_even_indexed_bf16_to_f32_128(
  %a: memref<8xbf16>) -> vector<4xf32>
{
  %0 = x86.avx.cvt.packed.even.indexed_to_f32 %a : memref<8xbf16> -> vector<4xf32>
  return %0 : vector<4xf32>
}

func.func @avxbf16_cvt_packed_even_indexed_bf16_to_f32_256(
  %a: memref<16xbf16>) -> vector<8xf32>
{
  %0 = x86.avx.cvt.packed.even.indexed_to_f32 %a : memref<16xbf16> -> vector<8xf32>
  return %0 : vector<8xf32>
}

func.func @avxbf16_cvt_packed_odd_indexed_bf16_to_f32_128(
  %a: memref<8xbf16>) -> vector<4xf32>
{
  %0 = x86.avx.cvt.packed.odd.indexed_to_f32 %a : memref<8xbf16> -> vector<4xf32>
  return %0 : vector<4xf32>
}

func.func @avxbf16_cvt_packed_odd_indexed_bf16_to_f32_256(
  %a: memref<16xbf16>) -> vector<8xf32>
{
  %0 = x86.avx.cvt.packed.odd.indexed_to_f32 %a : memref<16xbf16> -> vector<8xf32>
  return %0 : vector<8xf32>
}

func.func @avxbf16_bcst_bf16_to_f32_128(
  %a: memref<1xbf16>) -> vector<4xf32>
{
  %0 = x86.avx.bcst_to_f32.packed %a : memref<1xbf16> -> vector<4xf32>
  return %0 : vector<4xf32>
}

func.func @avxbf16_bcst_bf16_to_f32_256(
  %a: memref<1xbf16>) -> vector<8xf32>
{
  %0 = x86.avx.bcst_to_f32.packed %a : memref<1xbf16> -> vector<8xf32>
  return %0 : vector<8xf32>
}

func.func @avxf16_cvt_packed_even_indexed_f16_to_f32_128(
  %a: memref<8xf16>) -> vector<4xf32>
{
  %0 = x86.avx.cvt.packed.even.indexed_to_f32 %a : memref<8xf16> -> vector<4xf32>
  return %0 : vector<4xf32>
}

func.func @avxf16_cvt_packed_even_indexed_f16_to_f32_256(
  %a: memref<16xf16>) -> vector<8xf32>
{
  %0 = x86.avx.cvt.packed.even.indexed_to_f32 %a : memref<16xf16> -> vector<8xf32>
  return %0 : vector<8xf32>
}

func.func @avxf16_cvt_packed_odd_indexed_f16_to_f32_128(
  %a: memref<8xf16>) -> vector<4xf32>
{
  %0 = x86.avx.cvt.packed.odd.indexed_to_f32 %a : memref<8xf16> -> vector<4xf32>
  return %0 : vector<4xf32>
}

func.func @avxf16_cvt_packed_odd_indexed_f16_to_f32_256(
  %a: memref<16xf16>) -> vector<8xf32>
{
  %0 = x86.avx.cvt.packed.odd.indexed_to_f32 %a : memref<16xf16> -> vector<8xf32>
  return %0 : vector<8xf32>
}

func.func @avxf16_bcst_f16_to_f32_128(
  %a: memref<1xf16>) -> vector<4xf32>
{
  %0 = x86.avx.bcst_to_f32.packed %a : memref<1xf16> -> vector<4xf32>
  return %0 : vector<4xf32>
}

func.func @avxf16_bcst_f16_to_f32_256(
  %a: memref<1xf16>) -> vector<8xf32>
{
  %0 = x86.avx.bcst_to_f32.packed %a : memref<1xf16> -> vector<8xf32>
  return %0 : vector<8xf32>
}

func.func @avx_rsqrt(%a: vector<8xf32>) -> (vector<8xf32>)
{
  %0 = x86.avx.rsqrt %a : vector<8xf32>
  return %0 : vector<8xf32>
}

func.func @avx_dot(%a: vector<8xf32>, %b: vector<8xf32>) -> (vector<8xf32>)
{
  %0 = x86.avx.intr.dot %a, %b : vector<8xf32>
  return %0 : vector<8xf32>
}

func.func @avx_dot_i8_128(%w: vector<4xi32>, %a: vector<16xi8>,
    %b: vector<16xi8>) -> vector<4xi32> {
  %0 = x86.avx.dot.i8 %w, %a, %b : vector<16xi8> -> vector<4xi32>
  return %0 : vector<4xi32>
}

func.func @avx_dot_i8_256(%w: vector<8xi32>, %a: vector<32xi8>,
    %b: vector<32xi8>) -> vector<8xi32> {
  %0 = x86.avx.dot.i8 %w, %a, %b : vector<32xi8> -> vector<8xi32>
  return %0 : vector<8xi32>
}
"#,
            custom: r#"module {
  func.func @avx512_mask_rndscale(%arg0: vector<16xf32>, %arg1: vector<8xf64>, %arg2: i32, %arg3: i16, %arg4: i8) -> (vector<16xf32>, vector<8xf64>) {
    %0 = x86.avx512.mask.rndscale %arg0, %arg2, %arg0, %arg3, %arg2 : vector<16xf32>
    %1 = x86.avx512.mask.rndscale %arg1, %arg2, %arg1, %arg4, %arg2 : vector<8xf64>
    return %0, %1 : vector<16xf32>, vector<8xf64>
  }
  func.func @avx512_scalef(%arg0: vector<16xf32>, %arg1: vector<8xf64>, %arg2: i32, %arg3: i16, %arg4: i8) -> (vector<16xf32>, vector<8xf64>) {
    %0 = x86.avx512.mask.scalef %arg0, %arg0, %arg0, %arg3, %arg2 : vector<16xf32>
    %1 = x86.avx512.mask.scalef %arg1, %arg1, %arg1, %arg4, %arg2 : vector<8xf64>
    return %0, %1 : vector<16xf32>, vector<8xf64>
  }
  func.func @avx512_vp2intersect(%arg0: vector<16xi32>, %arg1: vector<8xi64>) -> (vector<16xi1>, vector<16xi1>, vector<8xi1>, vector<8xi1>) {
    %k1, %k2 = x86.avx512.vp2intersect %arg0, %arg0 : vector<16xi32>
    %k1_0, %k2_1 = x86.avx512.vp2intersect %arg1, %arg1 : vector<8xi64>
    return %k1, %k2, %k1_0, %k2_1 : vector<16xi1>, vector<16xi1>, vector<8xi1>, vector<8xi1>
  }
  func.func @avx512_mask_compress(%arg0: vector<16xi1>, %arg1: vector<16xf32>, %arg2: vector<8xi1>, %arg3: vector<8xi64>) -> (vector<16xf32>, vector<16xf32>, vector<8xi64>) {
    %0 = x86.avx512.mask.compress %arg0, %arg1 : vector<16xf32>
    %1 = x86.avx512.mask.compress %arg0, %arg1 {constant_src = dense<5.000000e+00> : vector<16xf32>} : vector<16xf32>
    %2 = x86.avx512.mask.compress %arg2, %arg3, %arg3 : vector<8xi64>, vector<8xi64>
    return %0, %1, %2 : vector<16xf32>, vector<16xf32>, vector<8xi64>
  }
  func.func @avx512bf16_dot_128(%arg0: vector<4xf32>, %arg1: vector<8xbf16>, %arg2: vector<8xbf16>) -> vector<4xf32> {
    %0 = x86.avx512.dot %arg0, %arg1, %arg2 : vector<8xbf16> -> vector<4xf32>
    return %0 : vector<4xf32>
  }
  func.func @avx512bf16_dot_256(%arg0: vector<8xf32>, %arg1: vector<16xbf16>, %arg2: vector<16xbf16>) -> vector<8xf32> {
    %0 = x86.avx512.dot %arg0, %arg1, %arg2 : vector<16xbf16> -> vector<8xf32>
    return %0 : vector<8xf32>
  }
  func.func @avx512bf16_dot_512(%arg0: vector<16xf32>, %arg1: vector<32xbf16>, %arg2: vector<32xbf16>) -> vector<16xf32> {
    %0 = x86.avx512.dot %arg0, %arg1, %arg2 : vector<32xbf16> -> vector<16xf32>
    return %0 : vector<16xf32>
  }
  func.func @avx512bf16_cvt_packed_f32_to_bf16_256(%arg0: vector<8xf32>) -> vector<8xbf16> {
    %0 = x86.avx512.cvt.packed.f32_to_bf16 %arg0 : vector<8xf32> -> vector<8xbf16>
    return %0 : vector<8xbf16>
  }
  func.func @avx512bf16_cvt_packed_f32_to_bf16_512(%arg0: vector<16xf32>) -> vector<16xbf16> {
    %0 = x86.avx512.cvt.packed.f32_to_bf16 %arg0 : vector<16xf32> -> vector<16xbf16>
    return %0 : vector<16xbf16>
  }
  func.func @avx10_dot_i8_512(%arg0: vector<16xi32>, %arg1: vector<64xi8>, %arg2: vector<64xi8>) -> vector<16xi32> {
    %0 = x86.avx10.dot.i8 %arg0, %arg1, %arg2 : vector<64xi8> -> vector<16xi32>
    return %0 : vector<16xi32>
  }
  func.func @avxbf16_cvt_packed_even_indexed_bf16_to_f32_128(%arg0: memref<8xbf16>) -> vector<4xf32> {
    %0 = x86.avx.cvt.packed.even.indexed_to_f32 %arg0 : memref<8xbf16> -> vector<4xf32>
    return %0 : vector<4xf32>
  }
  func.func @avxbf16_cvt_packed_even_indexed_bf16_to_f32_256(%arg0: memref<16xbf16>) -> vector<8xf32> {
    %0 = x86.avx.cvt.packed.even.indexed_to_f32 %arg0 : memref<16xbf16> -> vector<8xf32>
    return %0 : vector<8xf32>
  }
  func.func @avxbf16_cvt_packed_odd_indexed_bf16_to_f32_128(%arg0: memref<8xbf16>) -> vector<4xf32> {
    %0 = x86.avx.cvt.packed.odd.indexed_to_f32 %arg0 : memref<8xbf16> -> vector<4xf32>
    return %0 : vector<4xf32>
  }
  func.func @avxbf16_cvt_packed_odd_indexed_bf16_to_f32_256(%arg0: memref<16xbf16>) -> vector<8xf32> {
    %0 = x86.avx.cvt.packed.odd.indexed_to_f32 %arg0 : memref<16xbf16> -> vector<8xf32>
    return %0 : vector<8xf32>
  }
  func.func @avxbf16_bcst_bf16_to_f32_128(%arg0: memref<1xbf16>) -> vector<4xf32> {
    %0 = x86.avx.bcst_to_f32.packed %arg0 : memref<1xbf16> -> vector<4xf32>
    return %0 : vector<4xf32>
  }
  func.func @avxbf16_bcst_bf16_to_f32_256(%arg0: memref<1xbf16>) -> vector<8xf32> {
    %0 = x86.avx.bcst_to_f32.packed %arg0 : memref<1xbf16> -> vector<8xf32>
    return %0 : vector<8xf32>
  }
  func.func @avxf16_cvt_packed_even_indexed_f16_to_f32_128(%arg0: memref<8xf16>) -> vector<4xf32> {
    %0 = x86.avx.cvt.packed.even.indexed_to_f32 %arg0 : memref<8xf16> -> vector<4xf32>
    return %0 : vector<4xf32>
  }
  func.func @avxf16_cvt_packed_even_indexed_f16_to_f32_256(%arg0: memref<16xf16>) -> vector<8xf32> {
    %0 = x86.avx.cvt.packed.even.indexed_to_f32 %arg0 : memref<16xf16> -> vector<8xf32>
    return %0 : vector<8xf32>
  }
  func.func @avxf16_cvt_packed_odd_indexed_f16_to_f32_128(%arg0: memref<8xf16>) -> vector<4xf32> {
    %0 = x86.avx.cvt.packed.odd.indexed_to_f32 %arg0 : memref<8xf16> -> vector<4xf32>
    return %0 : vector<4xf32>
  }
  func.func @avxf16_cvt_packed_odd_indexed_f16_to_f32_256(%arg0: memref<16xf16>) -> vector<8xf32> {
    %0 = x86.avx.cvt.packed.odd.indexed_to_f32 %arg0 : memref<16xf16> -> vector<8xf32>
    return %0 : vector<8xf32>
  }
  func.func @avxf16_bcst_f16_to_f32_128(%arg0: memref<1xf16>) -> vector<4xf32> {
    %0 = x86.avx.bcst_to_f32.packed %arg0 : memref<1xf16> -> vector<4xf32>
    return %0 : vector<4xf32>
  }
  func.func @avxf16_bcst_f16_to_f32_256(%arg0: memref<1xf16>) -> vector<8xf32> {
    %0 = x86.avx.bcst_to_f32.packed %arg0 : memref<1xf16> -> vector<8xf32>
    return %0 : vector<8xf32>
  }
  func.func @avx_rsqrt(%arg0: vector<8xf32>) -> vector<8xf32> {
    %0 = x86.avx.rsqrt %arg0 : vector<8xf32>
    return %0 : vector<8xf32>
  }
  func.func @avx_dot(%arg0: vector<8xf32>, %arg1: vector<8xf32>) -> vector<8xf32> {
    %0 = x86.avx.intr.dot %arg0, %arg1 : vector<8xf32>
    return %0 : vector<8xf32>
  }
  func.func @avx_dot_i8_128(%arg0: vector<4xi32>, %arg1: vector<16xi8>, %arg2: vector<16xi8>) -> vector<4xi32> {
    %0 = x86.avx.dot.i8 %arg0, %arg1, %arg2 : vector<16xi8> -> vector<4xi32>
    return %0 : vector<4xi32>
  }
  func.func @avx_dot_i8_256(%arg0: vector<8xi32>, %arg1: vector<32xi8>, %arg2: vector<32xi8>) -> vector<8xi32> {
    %0 = x86.avx.dot.i8 %arg0, %arg1, %arg2 : vector<32xi8> -> vector<8xi32>
    return %0 : vector<8xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<16xf32>, vector<8xf64>, i32, i16, i8) -> (vector<16xf32>, vector<8xf64>), sym_name = "avx512_mask_rndscale"}> ({
  ^bb0(%arg46: vector<16xf32>, %arg47: vector<8xf64>, %arg48: i32, %arg49: i16, %arg50: i8):
    %29 = "x86.avx512.mask.rndscale"(%arg46, %arg48, %arg46, %arg49, %arg48) : (vector<16xf32>, i32, vector<16xf32>, i16, i32) -> vector<16xf32>
    %30 = "x86.avx512.mask.rndscale"(%arg47, %arg48, %arg47, %arg50, %arg48) : (vector<8xf64>, i32, vector<8xf64>, i8, i32) -> vector<8xf64>
    "func.return"(%29, %30) : (vector<16xf32>, vector<8xf64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<16xf32>, vector<8xf64>, i32, i16, i8) -> (vector<16xf32>, vector<8xf64>), sym_name = "avx512_scalef"}> ({
  ^bb0(%arg41: vector<16xf32>, %arg42: vector<8xf64>, %arg43: i32, %arg44: i16, %arg45: i8):
    %27 = "x86.avx512.mask.scalef"(%arg41, %arg41, %arg41, %arg44, %arg43) : (vector<16xf32>, vector<16xf32>, vector<16xf32>, i16, i32) -> vector<16xf32>
    %28 = "x86.avx512.mask.scalef"(%arg42, %arg42, %arg42, %arg45, %arg43) : (vector<8xf64>, vector<8xf64>, vector<8xf64>, i8, i32) -> vector<8xf64>
    "func.return"(%27, %28) : (vector<16xf32>, vector<8xf64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<16xi32>, vector<8xi64>) -> (vector<16xi1>, vector<16xi1>, vector<8xi1>, vector<8xi1>), sym_name = "avx512_vp2intersect"}> ({
  ^bb0(%arg39: vector<16xi32>, %arg40: vector<8xi64>):
    %25:2 = "x86.avx512.vp2intersect"(%arg39, %arg39) : (vector<16xi32>, vector<16xi32>) -> (vector<16xi1>, vector<16xi1>)
    %26:2 = "x86.avx512.vp2intersect"(%arg40, %arg40) : (vector<8xi64>, vector<8xi64>) -> (vector<8xi1>, vector<8xi1>)
    "func.return"(%25#0, %25#1, %26#0, %26#1) : (vector<16xi1>, vector<16xi1>, vector<8xi1>, vector<8xi1>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<16xi1>, vector<16xf32>, vector<8xi1>, vector<8xi64>) -> (vector<16xf32>, vector<16xf32>, vector<8xi64>), sym_name = "avx512_mask_compress"}> ({
  ^bb0(%arg35: vector<16xi1>, %arg36: vector<16xf32>, %arg37: vector<8xi1>, %arg38: vector<8xi64>):
    %22 = "x86.avx512.mask.compress"(%arg35, %arg36) : (vector<16xi1>, vector<16xf32>) -> vector<16xf32>
    %23 = "x86.avx512.mask.compress"(%arg35, %arg36) <{constant_src = dense<5.000000e+00> : vector<16xf32>}> : (vector<16xi1>, vector<16xf32>) -> vector<16xf32>
    %24 = "x86.avx512.mask.compress"(%arg37, %arg38, %arg38) : (vector<8xi1>, vector<8xi64>, vector<8xi64>) -> vector<8xi64>
    "func.return"(%22, %23, %24) : (vector<16xf32>, vector<16xf32>, vector<8xi64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xf32>, vector<8xbf16>, vector<8xbf16>) -> vector<4xf32>, sym_name = "avx512bf16_dot_128"}> ({
  ^bb0(%arg32: vector<4xf32>, %arg33: vector<8xbf16>, %arg34: vector<8xbf16>):
    %21 = "x86.avx512.dot"(%arg32, %arg33, %arg34) : (vector<4xf32>, vector<8xbf16>, vector<8xbf16>) -> vector<4xf32>
    "func.return"(%21) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<8xf32>, vector<16xbf16>, vector<16xbf16>) -> vector<8xf32>, sym_name = "avx512bf16_dot_256"}> ({
  ^bb0(%arg29: vector<8xf32>, %arg30: vector<16xbf16>, %arg31: vector<16xbf16>):
    %20 = "x86.avx512.dot"(%arg29, %arg30, %arg31) : (vector<8xf32>, vector<16xbf16>, vector<16xbf16>) -> vector<8xf32>
    "func.return"(%20) : (vector<8xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<16xf32>, vector<32xbf16>, vector<32xbf16>) -> vector<16xf32>, sym_name = "avx512bf16_dot_512"}> ({
  ^bb0(%arg26: vector<16xf32>, %arg27: vector<32xbf16>, %arg28: vector<32xbf16>):
    %19 = "x86.avx512.dot"(%arg26, %arg27, %arg28) : (vector<16xf32>, vector<32xbf16>, vector<32xbf16>) -> vector<16xf32>
    "func.return"(%19) : (vector<16xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<8xf32>) -> vector<8xbf16>, sym_name = "avx512bf16_cvt_packed_f32_to_bf16_256"}> ({
  ^bb0(%arg25: vector<8xf32>):
    %18 = "x86.avx512.cvt.packed.f32_to_bf16"(%arg25) : (vector<8xf32>) -> vector<8xbf16>
    "func.return"(%18) : (vector<8xbf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<16xf32>) -> vector<16xbf16>, sym_name = "avx512bf16_cvt_packed_f32_to_bf16_512"}> ({
  ^bb0(%arg24: vector<16xf32>):
    %17 = "x86.avx512.cvt.packed.f32_to_bf16"(%arg24) : (vector<16xf32>) -> vector<16xbf16>
    "func.return"(%17) : (vector<16xbf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<16xi32>, vector<64xi8>, vector<64xi8>) -> vector<16xi32>, sym_name = "avx10_dot_i8_512"}> ({
  ^bb0(%arg21: vector<16xi32>, %arg22: vector<64xi8>, %arg23: vector<64xi8>):
    %16 = "x86.avx10.dot.i8"(%arg21, %arg22, %arg23) : (vector<16xi32>, vector<64xi8>, vector<64xi8>) -> vector<16xi32>
    "func.return"(%16) : (vector<16xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<8xbf16>) -> vector<4xf32>, sym_name = "avxbf16_cvt_packed_even_indexed_bf16_to_f32_128"}> ({
  ^bb0(%arg20: memref<8xbf16>):
    %15 = "x86.avx.cvt.packed.even.indexed_to_f32"(%arg20) : (memref<8xbf16>) -> vector<4xf32>
    "func.return"(%15) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<16xbf16>) -> vector<8xf32>, sym_name = "avxbf16_cvt_packed_even_indexed_bf16_to_f32_256"}> ({
  ^bb0(%arg19: memref<16xbf16>):
    %14 = "x86.avx.cvt.packed.even.indexed_to_f32"(%arg19) : (memref<16xbf16>) -> vector<8xf32>
    "func.return"(%14) : (vector<8xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<8xbf16>) -> vector<4xf32>, sym_name = "avxbf16_cvt_packed_odd_indexed_bf16_to_f32_128"}> ({
  ^bb0(%arg18: memref<8xbf16>):
    %13 = "x86.avx.cvt.packed.odd.indexed_to_f32"(%arg18) : (memref<8xbf16>) -> vector<4xf32>
    "func.return"(%13) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<16xbf16>) -> vector<8xf32>, sym_name = "avxbf16_cvt_packed_odd_indexed_bf16_to_f32_256"}> ({
  ^bb0(%arg17: memref<16xbf16>):
    %12 = "x86.avx.cvt.packed.odd.indexed_to_f32"(%arg17) : (memref<16xbf16>) -> vector<8xf32>
    "func.return"(%12) : (vector<8xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<1xbf16>) -> vector<4xf32>, sym_name = "avxbf16_bcst_bf16_to_f32_128"}> ({
  ^bb0(%arg16: memref<1xbf16>):
    %11 = "x86.avx.bcst_to_f32.packed"(%arg16) : (memref<1xbf16>) -> vector<4xf32>
    "func.return"(%11) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<1xbf16>) -> vector<8xf32>, sym_name = "avxbf16_bcst_bf16_to_f32_256"}> ({
  ^bb0(%arg15: memref<1xbf16>):
    %10 = "x86.avx.bcst_to_f32.packed"(%arg15) : (memref<1xbf16>) -> vector<8xf32>
    "func.return"(%10) : (vector<8xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<8xf16>) -> vector<4xf32>, sym_name = "avxf16_cvt_packed_even_indexed_f16_to_f32_128"}> ({
  ^bb0(%arg14: memref<8xf16>):
    %9 = "x86.avx.cvt.packed.even.indexed_to_f32"(%arg14) : (memref<8xf16>) -> vector<4xf32>
    "func.return"(%9) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<16xf16>) -> vector<8xf32>, sym_name = "avxf16_cvt_packed_even_indexed_f16_to_f32_256"}> ({
  ^bb0(%arg13: memref<16xf16>):
    %8 = "x86.avx.cvt.packed.even.indexed_to_f32"(%arg13) : (memref<16xf16>) -> vector<8xf32>
    "func.return"(%8) : (vector<8xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<8xf16>) -> vector<4xf32>, sym_name = "avxf16_cvt_packed_odd_indexed_f16_to_f32_128"}> ({
  ^bb0(%arg12: memref<8xf16>):
    %7 = "x86.avx.cvt.packed.odd.indexed_to_f32"(%arg12) : (memref<8xf16>) -> vector<4xf32>
    "func.return"(%7) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<16xf16>) -> vector<8xf32>, sym_name = "avxf16_cvt_packed_odd_indexed_f16_to_f32_256"}> ({
  ^bb0(%arg11: memref<16xf16>):
    %6 = "x86.avx.cvt.packed.odd.indexed_to_f32"(%arg11) : (memref<16xf16>) -> vector<8xf32>
    "func.return"(%6) : (vector<8xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<1xf16>) -> vector<4xf32>, sym_name = "avxf16_bcst_f16_to_f32_128"}> ({
  ^bb0(%arg10: memref<1xf16>):
    %5 = "x86.avx.bcst_to_f32.packed"(%arg10) : (memref<1xf16>) -> vector<4xf32>
    "func.return"(%5) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<1xf16>) -> vector<8xf32>, sym_name = "avxf16_bcst_f16_to_f32_256"}> ({
  ^bb0(%arg9: memref<1xf16>):
    %4 = "x86.avx.bcst_to_f32.packed"(%arg9) : (memref<1xf16>) -> vector<8xf32>
    "func.return"(%4) : (vector<8xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<8xf32>) -> vector<8xf32>, sym_name = "avx_rsqrt"}> ({
  ^bb0(%arg8: vector<8xf32>):
    %3 = "x86.avx.rsqrt"(%arg8) : (vector<8xf32>) -> vector<8xf32>
    "func.return"(%3) : (vector<8xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<8xf32>, vector<8xf32>) -> vector<8xf32>, sym_name = "avx_dot"}> ({
  ^bb0(%arg6: vector<8xf32>, %arg7: vector<8xf32>):
    %2 = "x86.avx.intr.dot"(%arg6, %arg7) : (vector<8xf32>, vector<8xf32>) -> vector<8xf32>
    "func.return"(%2) : (vector<8xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xi32>, vector<16xi8>, vector<16xi8>) -> vector<4xi32>, sym_name = "avx_dot_i8_128"}> ({
  ^bb0(%arg3: vector<4xi32>, %arg4: vector<16xi8>, %arg5: vector<16xi8>):
    %1 = "x86.avx.dot.i8"(%arg3, %arg4, %arg5) : (vector<4xi32>, vector<16xi8>, vector<16xi8>) -> vector<4xi32>
    "func.return"(%1) : (vector<4xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<8xi32>, vector<32xi8>, vector<32xi8>) -> vector<8xi32>, sym_name = "avx_dot_i8_256"}> ({
  ^bb0(%arg0: vector<8xi32>, %arg1: vector<32xi8>, %arg2: vector<32xi8>):
    %0 = "x86.avx.dot.i8"(%arg0, %arg1, %arg2) : (vector<8xi32>, vector<32xi8>, vector<32xi8>) -> vector<8xi32>
    "func.return"(%0) : (vector<8xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept x86_dialect_cover_1 {
            input: r#"func.func @tloadstore(%stride: index,
    %arg0: memref<?xbf16>,
    %arg1: memref<?x?xbf16>,
    %arg2: memref<?x?xbf16, strided<[64, 1]>>) {
  %0 = arith.constant 0 : index
  %c64 = arith.constant 64 : index
  %1 = x86.amx.tile_load %arg0[%0], %stride : memref<?xbf16> into !x86.amx.tile<16x32xbf16>
  %2 = x86.amx.tile_load %arg1[%0, %0], %stride : memref<?x?xbf16> into !x86.amx.tile<16x32xbf16>
  %3 = x86.amx.tile_load %arg2[%0, %0] : memref<?x?xbf16, strided<[64, 1]>> into !x86.amx.tile<16x32xbf16>
  x86.amx.tile_store %arg0[%0], %3, %stride : memref<?xbf16>, !x86.amx.tile<16x32xbf16>
  x86.amx.tile_store %arg1[%0, %0], %1, %stride : memref<?x?xbf16>, !x86.amx.tile<16x32xbf16>
  x86.amx.tile_store %arg2[%0, %0], %2 : memref<?x?xbf16, strided<[64, 1]>>, !x86.amx.tile<16x32xbf16>
  return
}

func.func @tzero(%arg0: memref<?x?xbf16>) {
  %0 = arith.constant 0 : index
  %1 = x86.amx.tile_zero : !x86.amx.tile<16x16xbf16>
  x86.amx.tile_store %arg0[%0, %0], %1 : memref<?x?xbf16>, !x86.amx.tile<16x16xbf16>
  return
}

func.func @tmulf(%arg0: memref<?x?xbf16>, %arg1: memref<?x?xf32>) {
  %0 = arith.constant 0 : index
  %1 = x86.amx.tile_load %arg0[%0, %0] : memref<?x?xbf16> into !x86.amx.tile<16x32xbf16>
  %2 = x86.amx.tile_load %arg1[%0, %0] : memref<?x?xf32> into !x86.amx.tile<16x16xf32>
  %3 = x86.amx.tile_mulf %1, %1, %2 : !x86.amx.tile<16x32xbf16>, !x86.amx.tile<16x32xbf16>, !x86.amx.tile<16x16xf32>
  x86.amx.tile_store %arg1[%0, %0], %3 : memref<?x?xf32>, !x86.amx.tile<16x16xf32>
  return
}

// Verify the parsing/printing of the sign-extension annotation.
func.func @tmuli(%arg0: memref<?x?xi8>, %arg1: memref<?x?xi8>, %arg2: memref<?x?xi32>) {
  %0 = arith.constant 0 : index
  %1 = x86.amx.tile_load %arg0[%0, %0] : memref<?x?xi8> into !x86.amx.tile<16x64xi8>
  %2 = x86.amx.tile_load %arg1[%0, %0] : memref<?x?xi8> into !x86.amx.tile<16x64xi8>
  %3 = x86.amx.tile_load %arg2[%0, %0] : memref<?x?xi32> into !x86.amx.tile<16x16xi32>
  %4 = x86.amx.tile_muli %1 zext, %2 zext, %3 : !x86.amx.tile<16x64xi8>, !x86.amx.tile<16x64xi8>, !x86.amx.tile<16x16xi32>
  x86.amx.tile_store %arg2[%0, %0], %4 : memref<?x?xi32>, !x86.amx.tile<16x16xi32>
  // Verify the various `zext` combinations.
  %5 = x86.amx.tile_muli %1, %2 zext, %3 : !x86.amx.tile<16x64xi8>, !x86.amx.tile<16x64xi8>, !x86.amx.tile<16x16xi32>
  %6 = x86.amx.tile_muli %1 zext, %2, %3 : !x86.amx.tile<16x64xi8>, !x86.amx.tile<16x64xi8>, !x86.amx.tile<16x16xi32>
  %7 = x86.amx.tile_muli %1, %2, %3 : !x86.amx.tile<16x64xi8>, !x86.amx.tile<16x64xi8>, !x86.amx.tile<16x16xi32>
  return
}
"#,
            custom: r#"module {
  func.func @tloadstore(%arg0: index, %arg1: memref<?xbf16>, %arg2: memref<?x?xbf16>, %arg3: memref<?x?xbf16, strided<[64, 1]>>) {
    %c0 = arith.constant 0 : index
    %c64 = arith.constant 64 : index
    %0 = x86.amx.tile_load %arg1[%c0], %arg0 : memref<?xbf16> into !x86.amx.tile<16x32xbf16>
    %1 = x86.amx.tile_load %arg2[%c0, %c0], %arg0 : memref<?x?xbf16> into !x86.amx.tile<16x32xbf16>
    %2 = x86.amx.tile_load %arg3[%c0, %c0] : memref<?x?xbf16, strided<[64, 1]>> into !x86.amx.tile<16x32xbf16>
    x86.amx.tile_store %arg1[%c0], %2, %arg0 : memref<?xbf16>, !x86.amx.tile<16x32xbf16>
    x86.amx.tile_store %arg2[%c0, %c0], %0, %arg0 : memref<?x?xbf16>, !x86.amx.tile<16x32xbf16>
    x86.amx.tile_store %arg3[%c0, %c0], %1 : memref<?x?xbf16, strided<[64, 1]>>, !x86.amx.tile<16x32xbf16>
    return
  }
  func.func @tzero(%arg0: memref<?x?xbf16>) {
    %c0 = arith.constant 0 : index
    %0 = x86.amx.tile_zero : !x86.amx.tile<16x16xbf16>
    x86.amx.tile_store %arg0[%c0, %c0], %0 : memref<?x?xbf16>, !x86.amx.tile<16x16xbf16>
    return
  }
  func.func @tmulf(%arg0: memref<?x?xbf16>, %arg1: memref<?x?xf32>) {
    %c0 = arith.constant 0 : index
    %0 = x86.amx.tile_load %arg0[%c0, %c0] : memref<?x?xbf16> into !x86.amx.tile<16x32xbf16>
    %1 = x86.amx.tile_load %arg1[%c0, %c0] : memref<?x?xf32> into !x86.amx.tile<16x16xf32>
    %2 = x86.amx.tile_mulf %0, %0, %1 : !x86.amx.tile<16x32xbf16>, !x86.amx.tile<16x32xbf16>, !x86.amx.tile<16x16xf32>
    x86.amx.tile_store %arg1[%c0, %c0], %2 : memref<?x?xf32>, !x86.amx.tile<16x16xf32>
    return
  }
  func.func @tmuli(%arg0: memref<?x?xi8>, %arg1: memref<?x?xi8>, %arg2: memref<?x?xi32>) {
    %c0 = arith.constant 0 : index
    %0 = x86.amx.tile_load %arg0[%c0, %c0] : memref<?x?xi8> into !x86.amx.tile<16x64xi8>
    %1 = x86.amx.tile_load %arg1[%c0, %c0] : memref<?x?xi8> into !x86.amx.tile<16x64xi8>
    %2 = x86.amx.tile_load %arg2[%c0, %c0] : memref<?x?xi32> into !x86.amx.tile<16x16xi32>
    %3 = x86.amx.tile_muli %0 zext, %1 zext, %2 : !x86.amx.tile<16x64xi8>, !x86.amx.tile<16x64xi8>, !x86.amx.tile<16x16xi32>
    x86.amx.tile_store %arg2[%c0, %c0], %3 : memref<?x?xi32>, !x86.amx.tile<16x16xi32>
    %4 = x86.amx.tile_muli %0, %1 zext, %2 : !x86.amx.tile<16x64xi8>, !x86.amx.tile<16x64xi8>, !x86.amx.tile<16x16xi32>
    %5 = x86.amx.tile_muli %0 zext, %1, %2 : !x86.amx.tile<16x64xi8>, !x86.amx.tile<16x64xi8>, !x86.amx.tile<16x16xi32>
    %6 = x86.amx.tile_muli %0, %1, %2 : !x86.amx.tile<16x64xi8>, !x86.amx.tile<16x64xi8>, !x86.amx.tile<16x16xi32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, memref<?xbf16>, memref<?x?xbf16>, memref<?x?xbf16, strided<[64, 1]>>) -> (), sym_name = "tloadstore"}> ({
  ^bb0(%arg6: index, %arg7: memref<?xbf16>, %arg8: memref<?x?xbf16>, %arg9: memref<?x?xbf16, strided<[64, 1]>>):
    %14 = "arith.constant"() <{value = 0 : index}> : () -> index
    %15 = "arith.constant"() <{value = 64 : index}> : () -> index
    %16 = "x86.amx.tile_load"(%arg7, %14, %arg6) <{operandSegmentSizes = array<i32: 1, 1, 1>}> : (memref<?xbf16>, index, index) -> !x86.amx.tile<16x32xbf16>
    %17 = "x86.amx.tile_load"(%arg8, %14, %14, %arg6) <{operandSegmentSizes = array<i32: 1, 2, 1>}> : (memref<?x?xbf16>, index, index, index) -> !x86.amx.tile<16x32xbf16>
    %18 = "x86.amx.tile_load"(%arg9, %14, %14) <{operandSegmentSizes = array<i32: 1, 2, 0>}> : (memref<?x?xbf16, strided<[64, 1]>>, index, index) -> !x86.amx.tile<16x32xbf16>
    "x86.amx.tile_store"(%arg7, %14, %18, %arg6) <{operandSegmentSizes = array<i32: 1, 1, 1, 1>}> : (memref<?xbf16>, index, !x86.amx.tile<16x32xbf16>, index) -> ()
    "x86.amx.tile_store"(%arg8, %14, %14, %16, %arg6) <{operandSegmentSizes = array<i32: 1, 2, 1, 1>}> : (memref<?x?xbf16>, index, index, !x86.amx.tile<16x32xbf16>, index) -> ()
    "x86.amx.tile_store"(%arg9, %14, %14, %17) <{operandSegmentSizes = array<i32: 1, 2, 1, 0>}> : (memref<?x?xbf16, strided<[64, 1]>>, index, index, !x86.amx.tile<16x32xbf16>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?x?xbf16>) -> (), sym_name = "tzero"}> ({
  ^bb0(%arg5: memref<?x?xbf16>):
    %12 = "arith.constant"() <{value = 0 : index}> : () -> index
    %13 = "x86.amx.tile_zero"() : () -> !x86.amx.tile<16x16xbf16>
    "x86.amx.tile_store"(%arg5, %12, %12, %13) <{operandSegmentSizes = array<i32: 1, 2, 1, 0>}> : (memref<?x?xbf16>, index, index, !x86.amx.tile<16x16xbf16>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?x?xbf16>, memref<?x?xf32>) -> (), sym_name = "tmulf"}> ({
  ^bb0(%arg3: memref<?x?xbf16>, %arg4: memref<?x?xf32>):
    %8 = "arith.constant"() <{value = 0 : index}> : () -> index
    %9 = "x86.amx.tile_load"(%arg3, %8, %8) <{operandSegmentSizes = array<i32: 1, 2, 0>}> : (memref<?x?xbf16>, index, index) -> !x86.amx.tile<16x32xbf16>
    %10 = "x86.amx.tile_load"(%arg4, %8, %8) <{operandSegmentSizes = array<i32: 1, 2, 0>}> : (memref<?x?xf32>, index, index) -> !x86.amx.tile<16x16xf32>
    %11 = "x86.amx.tile_mulf"(%9, %9, %10) : (!x86.amx.tile<16x32xbf16>, !x86.amx.tile<16x32xbf16>, !x86.amx.tile<16x16xf32>) -> !x86.amx.tile<16x16xf32>
    "x86.amx.tile_store"(%arg4, %8, %8, %11) <{operandSegmentSizes = array<i32: 1, 2, 1, 0>}> : (memref<?x?xf32>, index, index, !x86.amx.tile<16x16xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?x?xi8>, memref<?x?xi8>, memref<?x?xi32>) -> (), sym_name = "tmuli"}> ({
  ^bb0(%arg0: memref<?x?xi8>, %arg1: memref<?x?xi8>, %arg2: memref<?x?xi32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "x86.amx.tile_load"(%arg0, %0, %0) <{operandSegmentSizes = array<i32: 1, 2, 0>}> : (memref<?x?xi8>, index, index) -> !x86.amx.tile<16x64xi8>
    %2 = "x86.amx.tile_load"(%arg1, %0, %0) <{operandSegmentSizes = array<i32: 1, 2, 0>}> : (memref<?x?xi8>, index, index) -> !x86.amx.tile<16x64xi8>
    %3 = "x86.amx.tile_load"(%arg2, %0, %0) <{operandSegmentSizes = array<i32: 1, 2, 0>}> : (memref<?x?xi32>, index, index) -> !x86.amx.tile<16x16xi32>
    %4 = "x86.amx.tile_muli"(%1, %2, %3) <{isZextLhs, isZextRhs}> : (!x86.amx.tile<16x64xi8>, !x86.amx.tile<16x64xi8>, !x86.amx.tile<16x16xi32>) -> !x86.amx.tile<16x16xi32>
    "x86.amx.tile_store"(%arg2, %0, %0, %4) <{operandSegmentSizes = array<i32: 1, 2, 1, 0>}> : (memref<?x?xi32>, index, index, !x86.amx.tile<16x16xi32>) -> ()
    %5 = "x86.amx.tile_muli"(%1, %2, %3) <{isZextRhs}> : (!x86.amx.tile<16x64xi8>, !x86.amx.tile<16x64xi8>, !x86.amx.tile<16x16xi32>) -> !x86.amx.tile<16x16xi32>
    %6 = "x86.amx.tile_muli"(%1, %2, %3) <{isZextLhs}> : (!x86.amx.tile<16x64xi8>, !x86.amx.tile<16x64xi8>, !x86.amx.tile<16x16xi32>) -> !x86.amx.tile<16x16xi32>
    %7 = "x86.amx.tile_muli"(%1, %2, %3) : (!x86.amx.tile<16x64xi8>, !x86.amx.tile<16x64xi8>, !x86.amx.tile<16x16xi32>) -> !x86.amx.tile<16x16xi32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept x86_dialect_cover_2 {
            input: r#"// This test shows how to implement a sparse vector-vector dot product with
// AVX512. It uses vp2intersect, mask.compress and vector.contract to compute
// the dot product of two sparse HW vectors of 8 float64 elements ("segment").
// Each sparse vector is represented by an index memref (A or C) and by a data
// memref (B or D), containing M or N elements.
//
// There are four different implementations:
// * `memref_dot_simple`: Simple O(N*M) implementation with two for loops.
// * `memref_dot_optimized`: An optimized O(N*M) version of the previous
//   implementation, where the second for loop skips over some elements.
// * `memref_dot_while`: An optimized O(N+M) implementation that utilizes a
//   single while loop, coiterating over both vectors.
// * `memref_dot_while_branchless`: An optimized O(N+M) implementation that
//   consists of a single while loop and has no branches within the loop.
//
// Output of llvm-mca:
// https://gist.github.com/matthias-springer/72e7ee1b3c467e7aefb6e1fd862e4841

#contraction_accesses = [
 affine_map<(i) -> (i)>,
 affine_map<(i) -> (i)>,
 affine_map<(i) -> ()>
]
#contraction_trait = {
  indexing_maps = #contraction_accesses,
  iterator_types = ["reduction"]
}

// Sparse vector dot product of two vectors.
func.func @vector_dot(%v_A : vector<8xi64>, %v_B : vector<8xf64>,
                 %v_C : vector<8xi64>, %v_D : vector<8xf64>) -> f64 {
  // Compute intersection of indices.
  %k0, %k1 = x86.avx512.vp2intersect %v_A, %v_C : vector<8xi64>

  // Filter out values without match and compress vector.
  %p0 = x86.avx512.mask.compress %k0, %v_B : vector<8xf64>
  %p1 = x86.avx512.mask.compress %k1, %v_D : vector<8xf64>

  // Dense vector dot product.
  %acc = arith.constant 0.0 : f64
  %r = vector.contract #contraction_trait %p0, %p1, %acc
      : vector<8xf64>, vector<8xf64> into f64

  return %r : f64
}

// Fill input memrefs will all zeros, so that they can be used with arbitrary
// input sizes up to 128 elements per sparse vector.
func.func @init_input(%m_A : memref<?xi64>, %m_B : memref<?xf64>,
                 %m_C : memref<?xi64>, %m_D : memref<?xf64>) {
  %c0 = arith.constant 0 : index
  %v_data = arith.constant dense<0.0> : vector<128xf64>
  %v_index = arith.constant dense<9223372036854775807> : vector<128xi64>

  vector.transfer_write %v_index, %m_A[%c0] : vector<128xi64>, memref<?xi64>
  vector.transfer_write %v_data, %m_B[%c0] : vector<128xf64>, memref<?xf64>
  vector.transfer_write %v_index, %m_C[%c0] : vector<128xi64>, memref<?xi64>
  vector.transfer_write %v_data, %m_D[%c0] : vector<128xf64>, memref<?xf64>

  return
}

func.func @fill_input_1(%m_A : memref<?xi64>, %m_B : memref<?xf64>,
                   %m_C : memref<?xi64>, %m_D : memref<?xf64>)
    -> (index, index){
  func.call @init_input(%m_A, %m_B, %m_C, %m_D)
      : (memref<?xi64>, memref<?xf64>, memref<?xi64>, memref<?xf64>) -> ()

  %c0 = arith.constant 0 : index

  %v_A = arith.constant dense<[0,  1,  10, 12, 13, 17, 18, 21,
                            51, 52, 57, 61, 62, 82, 98, 99]> : vector<16xi64>
  %v_B = arith.constant dense<[1., 5., 8., 3., 2., 1., 0., 9.,
                            6., 7., 7., 3., 5., 2., 9., 1.]> : vector<16xf64>
  %v_C = arith.constant dense<[1,  2,  5,  10, 11, 12, 47, 48,
                            67, 68, 69, 70, 71, 72, 77, 78,
                            79, 82, 83, 84, 85, 90, 91, 98]> : vector<24xi64>
  %v_D = arith.constant dense<[1., 5., 8., 3., 2., 1., 2., 9.,
                            6., 7., 7., 3., 5., 2., 9., 1.,
                            2., 9., 8., 7., 2., 0., 0., 4.]> : vector<24xf64>

  vector.transfer_write %v_A, %m_A[%c0] : vector<16xi64>, memref<?xi64>
  vector.transfer_write %v_B, %m_B[%c0] : vector<16xf64>, memref<?xf64>
  vector.transfer_write %v_C, %m_C[%c0] : vector<24xi64>, memref<?xi64>
  vector.transfer_write %v_D, %m_D[%c0] : vector<24xf64>, memref<?xf64>

  %M = arith.constant 16 : index
  %N = arith.constant 24 : index

  return %M, %N : index, index
}

func.func @fill_input_2(%m_A : memref<?xi64>, %m_B : memref<?xf64>,
                   %m_C : memref<?xi64>, %m_D : memref<?xf64>)
    -> (index, index){
  func.call @init_input(%m_A, %m_B, %m_C, %m_D)
      : (memref<?xi64>, memref<?xf64>, memref<?xi64>, memref<?xf64>) -> ()

  %c0 = arith.constant 0 : index

  %v_A = arith.constant dense<[0,  1,  3,  5,  6,  7,  8,  9,
                            51, 52, 57, 61, 62, 63, 65, 66]> : vector<16xi64>
  %v_B = arith.constant dense<[1., 5., 8., 3., 2., 1., 2., 9.,
                            6., 7., 7., 3., 5., 2., 9., 1.]> : vector<16xf64>
  %v_C = arith.constant dense<[6,  7,  11, 12, 15, 17, 19, 21,
                            30, 31, 33, 34, 37, 39, 40, 41,
                            42, 44, 45, 46, 47, 48, 49, 50,
                            62, 63, 64, 65, 66, 67, 68, 69,
                            70, 77, 78, 79, 81, 82, 89, 99]> : vector<40xi64>
  %v_D = arith.constant dense<[1., 5., 8., 3., 2., 1., 2., 9.,
                            6., 7., 7., 3., 5., 2., 9., 1.,
                            2., 9., 8., 7., 2., 1., 2., 4.,
                            4., 5., 8., 8., 2., 3., 5., 1.,
                            8., 6., 6., 4., 3., 8., 9., 2.]> : vector<40xf64>

  vector.transfer_write %v_A, %m_A[%c0] : vector<16xi64>, memref<?xi64>
  vector.transfer_write %v_B, %m_B[%c0] : vector<16xf64>, memref<?xf64>
  vector.transfer_write %v_C, %m_C[%c0] : vector<40xi64>, memref<?xi64>
  vector.transfer_write %v_D, %m_D[%c0] : vector<40xf64>, memref<?xf64>

  %M = arith.constant 16 : index
  %N = arith.constant 40 : index

  return %M, %N : index, index
}

// Simple vector dot product implementation: Intersect every segment of size 8
// in (%m_A, %m_B) with every segment of size 8 in (%m_C, %m_D).
func.func @memref_dot_simple(%m_A : memref<?xi64>, %m_B : memref<?xf64>,
                        %m_C : memref<?xi64>, %m_D : memref<?xf64>,
                        %M : index, %N : index)
    -> f64 {
  // Helper constants for loops.
  %c0 = arith.constant 0 : index
  %c8 = arith.constant 8 : index

  %data_zero = arith.constant 0.0 : f64
  %index_padding = arith.constant 9223372036854775807 : i64

  // Notation: %sum is the current (partial) aggregated dot product sum.

  %r0 = scf.for %a = %c0 to %M step %c8
      iter_args(%sum0 = %data_zero) -> (f64) {
    %v_A = vector.transfer_read %m_A[%a], %index_padding
        : memref<?xi64>, vector<8xi64>
    %v_B = vector.transfer_read %m_B[%a], %data_zero
        : memref<?xf64>, vector<8xf64>

    %r1 = scf.for %b = %c0 to %N step %c8
        iter_args(%sum1 = %sum0) -> (f64) {
      %v_C = vector.transfer_read %m_C[%b], %index_padding
          : memref<?xi64>, vector<8xi64>
      %v_D = vector.transfer_read %m_D[%b], %data_zero
          : memref<?xf64>, vector<8xf64>

      %subresult = func.call @vector_dot(%v_A, %v_B, %v_C, %v_D)
          : (vector<8xi64>, vector<8xf64>, vector<8xi64>, vector<8xf64>) -> f64
      %r2 = arith.addf %sum1, %subresult : f64
      scf.yield %r2 : f64
    }

    scf.yield %r1 : f64
  }

  return %r0 : f64
}

// Optimized vector dot product implementation: Taking advantage of the fact
// that indices in %m_A and %m_C are sorted ascendingly, skip over segments
// in (%m_C, %m_D) that are know to have no intersection with the current
// segment from (%m_A, %m_B).
func.func @memref_dot_optimized(%m_A : memref<?xi64>, %m_B : memref<?xf64>,
                           %m_C : memref<?xi64>, %m_D : memref<?xf64>,
                           %M : index, %N : index)
    -> f64 {
  // Helper constants for loops.
  %c0 = arith.constant 0 : index
  %c7 = arith.constant 7 : index
  %c8 = arith.constant 8 : index

  %data_zero = arith.constant 0.0 : f64
  %index_padding = arith.constant 9223372036854775807 : i64

  // Notation: %sum is the current (partial) aggregated dot product sum.
  // %j_start is the value from which the inner for loop starts iterating. This
  // value keeps increasing if earlier segments of (%m_C, %m_D) are known to
  // be no longer needed.

  %r0, %t0 = scf.for %a = %c0 to %M step %c8
      iter_args(%sum0 = %data_zero, %b_start0 = %c0) -> (f64, index) {
    %v_A = vector.transfer_read %m_A[%a], %index_padding
        : memref<?xi64>, vector<8xi64>
    %segA_min = vector.extract %v_A[%c0] : i64 from vector<8xi64>

    %r1, %next_b_start0 = scf.for %b = %b_start0 to %N step %c8
        iter_args(%sum1 = %sum0, %b_start1 = %b_start0) -> (f64, index) {
      %v_C = vector.transfer_read %m_C[%b], %index_padding
          : memref<?xi64>, vector<8xi64>
      %segB_max = vector.extract %v_C[%c7] : i64 from vector<8xi64>
      %seg1_done = arith.cmpi "slt", %segB_max, %segA_min : i64

      %r2, %next_b_start1 = scf.if %seg1_done -> (f64, index) {
        // %v_C segment is done, no need to examine this one again (ever).
        %next_b_start2 = arith.addi %b_start1, %c8 : index
        scf.yield %sum1, %next_b_start2 : f64, index
      } else {
        %v_B = vector.transfer_read %m_B[%a], %data_zero
            : memref<?xf64>, vector<8xf64>
        %v_D = vector.transfer_read %m_D[%b], %data_zero
            : memref<?xf64>, vector<8xf64>

        %subresult = func.call @vector_dot(%v_A, %v_B, %v_C, %v_D)
            : (vector<8xi64>, vector<8xf64>, vector<8xi64>, vector<8xf64>)
                -> f64
        %r3 = arith.addf %sum1, %subresult : f64
        scf.yield %r3, %b_start1 : f64, index
      }

      scf.yield %r2, %next_b_start1 : f64, index
    }

    scf.yield %r1, %next_b_start0 : f64, index
  }

  return %r0 : f64
}

// Vector dot product with a while loop. Implemented as follows:
//
// r = 0.0, a = 0, b = 0
// while (a < M && b < N) {
//   segA = A[a:a+8], segB = B[b:b+8]
//   if   (segB[7] < segA[0]) b += 8
//   elif (segA[7] < segB[0]) a += 8
//   else {
//     r += vector_dot(...)
//     if   (segA[7] < segB[7]) a += 8
//     elif (segB[7] < segA[7]) b += 8
//     else                     a += 8, b += 8
//   }
// }
func.func @memref_dot_while(%m_A : memref<?xi64>, %m_B : memref<?xf64>,
                       %m_C : memref<?xi64>, %m_D : memref<?xf64>,
                       %M : index, %N : index)
    -> f64 {
  // Helper constants for loops.
  %c0 = arith.constant 0 : index
  %c7 = arith.constant 7 : index
  %c8 = arith.constant 8 : index

  %data_zero = arith.constant 0.0 : f64
  %index_padding = arith.constant 9223372036854775807 : i64

  %r0, %a0, %b0 = scf.while (%r1 = %data_zero, %a1 = %c0, %b1 = %c0)
      : (f64, index, index) -> (f64, index, index) {
    %cond_i = arith.cmpi "slt", %a1, %M : index
    %cond_j = arith.cmpi "slt", %b1, %N : index
    %cond = arith.andi %cond_i, %cond_j : i1
    scf.condition(%cond) %r1, %a1, %b1 : f64, index, index
  } do {
  ^bb0(%r1 : f64, %a1 : index, %b1 : index):
    // v_A, v_B, seg*_* could be part of the loop state to avoid a few
    // redundant reads.
    %v_A = vector.transfer_read %m_A[%a1], %index_padding
        : memref<?xi64>, vector<8xi64>
    %v_C = vector.transfer_read %m_C[%b1], %index_padding
        : memref<?xi64>, vector<8xi64>

    %segA_min = vector.extract %v_A[%c0] : i64 from vector<8xi64>
    %segA_max = vector.extract %v_A[%c7] : i64 from vector<8xi64>
    %segB_min = vector.extract %v_C[%c0] : i64 from vector<8xi64>
    %segB_max = vector.extract %v_C[%c7] : i64 from vector<8xi64>

    %seg1_done = arith.cmpi "slt", %segB_max, %segA_min : i64
    %r2, %a2, %b2 = scf.if %seg1_done -> (f64, index, index) {
      %b3 = arith.addi %b1, %c8 : index
      scf.yield %r1, %a1, %b3 : f64, index, index
    } else {
      %seg0_done = arith.cmpi "slt", %segA_max, %segB_min : i64
      %r4, %a4, %b4 = scf.if %seg0_done -> (f64, index, index) {
        %a5 = arith.addi %a1, %c8 : index
        scf.yield %r1, %a5, %b1 : f64, index, index
      } else {
        %v_B = vector.transfer_read %m_B[%a1], %data_zero
            : memref<?xf64>, vector<8xf64>
        %v_D = vector.transfer_read %m_D[%b1], %data_zero
            : memref<?xf64>, vector<8xf64>

        %subresult = func.call @vector_dot(%v_A, %v_B, %v_C, %v_D)
            : (vector<8xi64>, vector<8xf64>, vector<8xi64>, vector<8xf64>)
                -> f64
        %r6 = arith.addf %r1, %subresult : f64

        %incr_a = arith.cmpi "slt", %segA_max, %segB_max : i64
        %a6, %b6 = scf.if %incr_a -> (index, index) {
          %a7 = arith.addi %a1, %c8 : index
          scf.yield %a7, %b1 : index, index
        } else {
          %incr_b = arith.cmpi "slt", %segB_max, %segA_max : i64
          %a8, %b8 = scf.if %incr_b -> (index, index) {
            %b9 = arith.addi %b1, %c8 : index
            scf.yield %a1, %b9 : index, index
          } else {
            %a10 = arith.addi %a1, %c8 : index
            %b10 = arith.addi %b1, %c8 : index
            scf.yield %a10, %b10 : index, index
          }
          scf.yield %a8, %b8 : index, index
        }
        scf.yield %r6, %a6, %b6 : f64, index, index
      }
      scf.yield %r4, %a4, %b4 : f64, index, index
    }
    scf.yield %r2, %a2, %b2 : f64, index, index
  }

  return %r0 : f64
}

// Vector dot product with a while loop that has no branches (apart from the
// while loop itself). Implemented as follows:
//
// r = 0.0, a = 0, b = 0
// while (a < M && b < N) {
//   segA = A[a:a+8], segB = B[b:b+8]
//   r += vector_dot(...)
//   a += (segA[7] <= segB[7]) * 8
//   b += (segB[7] <= segA[7]) * 8
// }
func.func @memref_dot_while_branchless(%m_A : memref<?xi64>, %m_B : memref<?xf64>,
                                  %m_C : memref<?xi64>, %m_D : memref<?xf64>,
                                  %M : index, %N : index)
    -> f64 {
  // Helper constants for loops.
  %c0 = arith.constant 0 : index
  %c7 = arith.constant 7 : index
  %c8 = arith.constant 8 : index

  %data_zero = arith.constant 0.0 : f64
  %index_padding = arith.constant 9223372036854775807 : i64

  %r0, %a0, %b0 = scf.while (%r1 = %data_zero, %a1 = %c0, %b1 = %c0)
      : (f64, index, index) -> (f64, index, index) {
    %cond_i = arith.cmpi "slt", %a1, %M : index
    %cond_j = arith.cmpi "slt", %b1, %N : index
    %cond = arith.andi %cond_i, %cond_j : i1
    scf.condition(%cond) %r1, %a1, %b1 : f64, index, index
  } do {
  ^bb0(%r1 : f64, %a1 : index, %b1 : index):
    // v_A, v_B, seg*_* could be part of the loop state to avoid a few
    // redundant reads.
    %v_A = vector.transfer_read %m_A[%a1], %index_padding
        : memref<?xi64>, vector<8xi64>
    %v_B = vector.transfer_read %m_B[%a1], %data_zero
        : memref<?xf64>, vector<8xf64>
    %v_C = vector.transfer_read %m_C[%b1], %index_padding
        : memref<?xi64>, vector<8xi64>
    %v_D = vector.transfer_read %m_D[%b1], %data_zero
        : memref<?xf64>, vector<8xf64>

    %subresult = func.call @vector_dot(%v_A, %v_B, %v_C, %v_D)
        : (vector<8xi64>, vector<8xf64>, vector<8xi64>, vector<8xf64>)
            -> f64
    %r2 = arith.addf %r1, %subresult : f64

    %segA_max = vector.extract %v_A[%c7] : i64 from vector<8xi64>
    %segB_max = vector.extract %v_C[%c7] : i64 from vector<8xi64>

    %cond_a = arith.cmpi "sle", %segA_max, %segB_max : i64
    %cond_a_i64 = arith.extui %cond_a : i1 to i64
    %cond_a_idx = arith.index_cast %cond_a_i64 : i64 to index
    %incr_a = arith.muli %cond_a_idx, %c8 : index
    %a2 = arith.addi %a1, %incr_a : index

    %cond_b = arith.cmpi "sle", %segB_max, %segA_max : i64
    %cond_b_i64 = arith.extui %cond_b : i1 to i64
    %cond_b_idx = arith.index_cast %cond_b_i64 : i64 to index
    %incr_b = arith.muli %cond_b_idx, %c8 : index
    %b2 = arith.addi %b1, %incr_b : index

    scf.yield %r2, %a2, %b2 : f64, index, index
  }

  return %r0 : f64
}

func.func @entry() -> i32 {
  // Initialize large buffers that can be used for multiple test cases of
  // different sizes.
  %b_A = memref.alloc() : memref<128xi64>
  %b_B = memref.alloc() : memref<128xf64>
  %b_C = memref.alloc() : memref<128xi64>
  %b_D = memref.alloc() : memref<128xf64>

  %m_A = memref.cast %b_A : memref<128xi64> to memref<?xi64>
  %m_B = memref.cast %b_B : memref<128xf64> to memref<?xf64>
  %m_C = memref.cast %b_C : memref<128xi64> to memref<?xi64>
  %m_D = memref.cast %b_D : memref<128xf64> to memref<?xf64>

  // --- Test case 1 ---.
  // M and N must be a multiple of 8 if smaller than 128.
  // (Because padding kicks in only for out-of-bounds accesses.)
  %M1, %N1 = func.call @fill_input_1(%m_A, %m_B, %m_C, %m_D)
      : (memref<?xi64>, memref<?xf64>, memref<?xi64>, memref<?xf64>)
          -> (index, index)

  %r0 = func.call @memref_dot_simple(%m_A, %m_B, %m_C, %m_D, %M1, %N1)
      : (memref<?xi64>, memref<?xf64>, memref<?xi64>, memref<?xf64>,
         index, index) -> f64
  vector.print %r0 : f64

  %r1 = func.call @memref_dot_optimized(%m_A, %m_B, %m_C, %m_D, %M1, %N1)
      : (memref<?xi64>, memref<?xf64>, memref<?xi64>, memref<?xf64>,
         index, index) -> f64
  vector.print %r1 : f64

  %r2 = func.call @memref_dot_while(%m_A, %m_B, %m_C, %m_D, %M1, %N1)
      : (memref<?xi64>, memref<?xf64>, memref<?xi64>, memref<?xf64>,
         index, index) -> f64
  vector.print %r2 : f64

  %r6 = func.call @memref_dot_while_branchless(%m_A, %m_B, %m_C, %m_D, %M1, %N1)
      : (memref<?xi64>, memref<?xf64>, memref<?xi64>, memref<?xf64>,
         index, index) -> f64
  vector.print %r6 : f64

  // --- Test case 2 ---.
  // M and N must be a multiple of 8 if smaller than 128.
  // (Because padding kicks in only for out-of-bounds accesses.)
  %M2, %N2 = func.call @fill_input_2(%m_A, %m_B, %m_C, %m_D)
      : (memref<?xi64>, memref<?xf64>, memref<?xi64>, memref<?xf64>)
          -> (index, index)

  %r3 = func.call @memref_dot_simple(%m_A, %m_B, %m_C, %m_D, %M2, %N2)
      : (memref<?xi64>, memref<?xf64>, memref<?xi64>, memref<?xf64>,
         index, index) -> f64
  vector.print %r3 : f64

  %r4 = func.call @memref_dot_optimized(%m_A, %m_B, %m_C, %m_D, %M2, %N2)
      : (memref<?xi64>, memref<?xf64>, memref<?xi64>, memref<?xf64>,
         index, index) -> f64
  vector.print %r4 : f64

  %r5 = func.call @memref_dot_while(%m_A, %m_B, %m_C, %m_D, %M2, %N2)
      : (memref<?xi64>, memref<?xf64>, memref<?xi64>, memref<?xf64>,
         index, index) -> f64
  vector.print %r5 : f64

  %r7 = func.call @memref_dot_while_branchless(%m_A, %m_B, %m_C, %m_D, %M2, %N2)
      : (memref<?xi64>, memref<?xf64>, memref<?xi64>, memref<?xf64>,
         index, index) -> f64
  vector.print %r7 : f64

  // Release all resources.
  memref.dealloc %b_A : memref<128xi64>
  memref.dealloc %b_B : memref<128xf64>
  memref.dealloc %b_C : memref<128xi64>
  memref.dealloc %b_D : memref<128xf64>

  %r = arith.constant 0 : i32
  return %r : i32
}
"#,
            custom: r#"#map = affine_map<(d0) -> (d0)>
#map1 = affine_map<(d0) -> ()>
module {
  func.func @vector_dot(%arg0: vector<8xi64>, %arg1: vector<8xf64>, %arg2: vector<8xi64>, %arg3: vector<8xf64>) -> f64 {
    %k1, %k2 = x86.avx512.vp2intersect %arg0, %arg2 : vector<8xi64>
    %0 = x86.avx512.mask.compress %k1, %arg1 : vector<8xf64>
    %1 = x86.avx512.mask.compress %k2, %arg3 : vector<8xf64>
    %cst = arith.constant 0.000000e+00 : f64
    %2 = vector.contract {indexing_maps = [#map, #map, #map1], iterator_types = ["reduction"], kind = #vector.kind<add>} %0, %1, %cst : vector<8xf64>, vector<8xf64> into f64
    return %2 : f64
  }
  func.func @init_input(%arg0: memref<?xi64>, %arg1: memref<?xf64>, %arg2: memref<?xi64>, %arg3: memref<?xf64>) {
    %c0 = arith.constant 0 : index
    %cst = arith.constant dense<0.000000e+00> : vector<128xf64>
    %cst_0 = arith.constant dense<9223372036854775807> : vector<128xi64>
    vector.transfer_write %cst_0, %arg0[%c0] : vector<128xi64>, memref<?xi64>
    vector.transfer_write %cst, %arg1[%c0] : vector<128xf64>, memref<?xf64>
    vector.transfer_write %cst_0, %arg2[%c0] : vector<128xi64>, memref<?xi64>
    vector.transfer_write %cst, %arg3[%c0] : vector<128xf64>, memref<?xf64>
    return
  }
  func.func @fill_input_1(%arg0: memref<?xi64>, %arg1: memref<?xf64>, %arg2: memref<?xi64>, %arg3: memref<?xf64>) -> (index, index) {
    call @init_input(%arg0, %arg1, %arg2, %arg3) : (memref<?xi64>, memref<?xf64>, memref<?xi64>, memref<?xf64>) -> ()
    %c0 = arith.constant 0 : index
    %cst = arith.constant dense<[0, 1, 10, 12, 13, 17, 18, 21, 51, 52, 57, 61, 62, 82, 98, 99]> : vector<16xi64>
    %cst_0 = arith.constant dense<[1.000000e+00, 5.000000e+00, 8.000000e+00, 3.000000e+00, 2.000000e+00, 1.000000e+00, 0.000000e+00, 9.000000e+00, 6.000000e+00, 7.000000e+00, 7.000000e+00, 3.000000e+00, 5.000000e+00, 2.000000e+00, 9.000000e+00, 1.000000e+00]> : vector<16xf64>
    %cst_1 = arith.constant dense<[1, 2, 5, 10, 11, 12, 47, 48, 67, 68, 69, 70, 71, 72, 77, 78, 79, 82, 83, 84, 85, 90, 91, 98]> : vector<24xi64>
    %cst_2 = arith.constant dense<[1.000000e+00, 5.000000e+00, 8.000000e+00, 3.000000e+00, 2.000000e+00, 1.000000e+00, 2.000000e+00, 9.000000e+00, 6.000000e+00, 7.000000e+00, 7.000000e+00, 3.000000e+00, 5.000000e+00, 2.000000e+00, 9.000000e+00, 1.000000e+00, 2.000000e+00, 9.000000e+00, 8.000000e+00, 7.000000e+00, 2.000000e+00, 0.000000e+00, 0.000000e+00, 4.000000e+00]> : vector<24xf64>
    vector.transfer_write %cst, %arg0[%c0] : vector<16xi64>, memref<?xi64>
    vector.transfer_write %cst_0, %arg1[%c0] : vector<16xf64>, memref<?xf64>
    vector.transfer_write %cst_1, %arg2[%c0] : vector<24xi64>, memref<?xi64>
    vector.transfer_write %cst_2, %arg3[%c0] : vector<24xf64>, memref<?xf64>
    %c16 = arith.constant 16 : index
    %c24 = arith.constant 24 : index
    return %c16, %c24 : index, index
  }
  func.func @fill_input_2(%arg0: memref<?xi64>, %arg1: memref<?xf64>, %arg2: memref<?xi64>, %arg3: memref<?xf64>) -> (index, index) {
    call @init_input(%arg0, %arg1, %arg2, %arg3) : (memref<?xi64>, memref<?xf64>, memref<?xi64>, memref<?xf64>) -> ()
    %c0 = arith.constant 0 : index
    %cst = arith.constant dense<[0, 1, 3, 5, 6, 7, 8, 9, 51, 52, 57, 61, 62, 63, 65, 66]> : vector<16xi64>
    %cst_0 = arith.constant dense<[1.000000e+00, 5.000000e+00, 8.000000e+00, 3.000000e+00, 2.000000e+00, 1.000000e+00, 2.000000e+00, 9.000000e+00, 6.000000e+00, 7.000000e+00, 7.000000e+00, 3.000000e+00, 5.000000e+00, 2.000000e+00, 9.000000e+00, 1.000000e+00]> : vector<16xf64>
    %cst_1 = arith.constant dense<[6, 7, 11, 12, 15, 17, 19, 21, 30, 31, 33, 34, 37, 39, 40, 41, 42, 44, 45, 46, 47, 48, 49, 50, 62, 63, 64, 65, 66, 67, 68, 69, 70, 77, 78, 79, 81, 82, 89, 99]> : vector<40xi64>
    %cst_2 = arith.constant dense<[1.000000e+00, 5.000000e+00, 8.000000e+00, 3.000000e+00, 2.000000e+00, 1.000000e+00, 2.000000e+00, 9.000000e+00, 6.000000e+00, 7.000000e+00, 7.000000e+00, 3.000000e+00, 5.000000e+00, 2.000000e+00, 9.000000e+00, 1.000000e+00, 2.000000e+00, 9.000000e+00, 8.000000e+00, 7.000000e+00, 2.000000e+00, 1.000000e+00, 2.000000e+00, 4.000000e+00, 4.000000e+00, 5.000000e+00, 8.000000e+00, 8.000000e+00, 2.000000e+00, 3.000000e+00, 5.000000e+00, 1.000000e+00, 8.000000e+00, 6.000000e+00, 6.000000e+00, 4.000000e+00, 3.000000e+00, 8.000000e+00, 9.000000e+00, 2.000000e+00]> : vector<40xf64>
    vector.transfer_write %cst, %arg0[%c0] : vector<16xi64>, memref<?xi64>
    vector.transfer_write %cst_0, %arg1[%c0] : vector<16xf64>, memref<?xf64>
    vector.transfer_write %cst_1, %arg2[%c0] : vector<40xi64>, memref<?xi64>
    vector.transfer_write %cst_2, %arg3[%c0] : vector<40xf64>, memref<?xf64>
    %c16 = arith.constant 16 : index
    %c40 = arith.constant 40 : index
    return %c16, %c40 : index, index
  }
  func.func @memref_dot_simple(%arg0: memref<?xi64>, %arg1: memref<?xf64>, %arg2: memref<?xi64>, %arg3: memref<?xf64>, %arg4: index, %arg5: index) -> f64 {
    %c0 = arith.constant 0 : index
    %c8 = arith.constant 8 : index
    %cst = arith.constant 0.000000e+00 : f64
    %c9223372036854775807_i64 = arith.constant 9223372036854775807 : i64
    %0 = scf.for %arg6 = %c0 to %arg4 step %c8 iter_args(%arg7 = %cst) -> (f64) {
      %1 = vector.transfer_read %arg0[%arg6], %c9223372036854775807_i64 : memref<?xi64>, vector<8xi64>
      %2 = vector.transfer_read %arg1[%arg6], %cst : memref<?xf64>, vector<8xf64>
      %3 = scf.for %arg8 = %c0 to %arg5 step %c8 iter_args(%arg9 = %arg7) -> (f64) {
        %4 = vector.transfer_read %arg2[%arg8], %c9223372036854775807_i64 : memref<?xi64>, vector<8xi64>
        %5 = vector.transfer_read %arg3[%arg8], %cst : memref<?xf64>, vector<8xf64>
        %6 = func.call @vector_dot(%1, %2, %4, %5) : (vector<8xi64>, vector<8xf64>, vector<8xi64>, vector<8xf64>) -> f64
        %7 = arith.addf %arg9, %6 : f64
        scf.yield %7 : f64
      }
      scf.yield %3 : f64
    }
    return %0 : f64
  }
  func.func @memref_dot_optimized(%arg0: memref<?xi64>, %arg1: memref<?xf64>, %arg2: memref<?xi64>, %arg3: memref<?xf64>, %arg4: index, %arg5: index) -> f64 {
    %c0 = arith.constant 0 : index
    %c7 = arith.constant 7 : index
    %c8 = arith.constant 8 : index
    %cst = arith.constant 0.000000e+00 : f64
    %c9223372036854775807_i64 = arith.constant 9223372036854775807 : i64
    %0:2 = scf.for %arg6 = %c0 to %arg4 step %c8 iter_args(%arg7 = %cst, %arg8 = %c0) -> (f64, index) {
      %1 = vector.transfer_read %arg0[%arg6], %c9223372036854775807_i64 : memref<?xi64>, vector<8xi64>
      %2 = vector.extract %1[%c0] : i64 from vector<8xi64>
      %3:2 = scf.for %arg9 = %arg8 to %arg5 step %c8 iter_args(%arg10 = %arg7, %arg11 = %arg8) -> (f64, index) {
        %4 = vector.transfer_read %arg2[%arg9], %c9223372036854775807_i64 : memref<?xi64>, vector<8xi64>
        %5 = vector.extract %4[%c7] : i64 from vector<8xi64>
        %6 = arith.cmpi slt, %5, %2 : i64
        %7:2 = scf.if %6 -> (f64, index) {
          %8 = arith.addi %arg11, %c8 : index
          scf.yield %arg10, %8 : f64, index
        } else {
          %8 = vector.transfer_read %arg1[%arg6], %cst : memref<?xf64>, vector<8xf64>
          %9 = vector.transfer_read %arg3[%arg9], %cst : memref<?xf64>, vector<8xf64>
          %10 = func.call @vector_dot(%1, %8, %4, %9) : (vector<8xi64>, vector<8xf64>, vector<8xi64>, vector<8xf64>) -> f64
          %11 = arith.addf %arg10, %10 : f64
          scf.yield %11, %arg11 : f64, index
        }
        scf.yield %7#0, %7#1 : f64, index
      }
      scf.yield %3#0, %3#1 : f64, index
    }
    return %0#0 : f64
  }
  func.func @memref_dot_while(%arg0: memref<?xi64>, %arg1: memref<?xf64>, %arg2: memref<?xi64>, %arg3: memref<?xf64>, %arg4: index, %arg5: index) -> f64 {
    %c0 = arith.constant 0 : index
    %c7 = arith.constant 7 : index
    %c8 = arith.constant 8 : index
    %cst = arith.constant 0.000000e+00 : f64
    %c9223372036854775807_i64 = arith.constant 9223372036854775807 : i64
    %0:3 = scf.while (%arg6 = %cst, %arg7 = %c0, %arg8 = %c0) : (f64, index, index) -> (f64, index, index) {
      %1 = arith.cmpi slt, %arg7, %arg4 : index
      %2 = arith.cmpi slt, %arg8, %arg5 : index
      %3 = arith.andi %1, %2 : i1
      scf.condition(%3) %arg6, %arg7, %arg8 : f64, index, index
    } do {
    ^bb0(%arg6: f64, %arg7: index, %arg8: index):
      %1 = vector.transfer_read %arg0[%arg7], %c9223372036854775807_i64 : memref<?xi64>, vector<8xi64>
      %2 = vector.transfer_read %arg2[%arg8], %c9223372036854775807_i64 : memref<?xi64>, vector<8xi64>
      %3 = vector.extract %1[%c0] : i64 from vector<8xi64>
      %4 = vector.extract %1[%c7] : i64 from vector<8xi64>
      %5 = vector.extract %2[%c0] : i64 from vector<8xi64>
      %6 = vector.extract %2[%c7] : i64 from vector<8xi64>
      %7 = arith.cmpi slt, %6, %3 : i64
      %8:3 = scf.if %7 -> (f64, index, index) {
        %9 = arith.addi %arg8, %c8 : index
        scf.yield %arg6, %arg7, %9 : f64, index, index
      } else {
        %9 = arith.cmpi slt, %4, %5 : i64
        %10:3 = scf.if %9 -> (f64, index, index) {
          %11 = arith.addi %arg7, %c8 : index
          scf.yield %arg6, %11, %arg8 : f64, index, index
        } else {
          %11 = vector.transfer_read %arg1[%arg7], %cst : memref<?xf64>, vector<8xf64>
          %12 = vector.transfer_read %arg3[%arg8], %cst : memref<?xf64>, vector<8xf64>
          %13 = func.call @vector_dot(%1, %11, %2, %12) : (vector<8xi64>, vector<8xf64>, vector<8xi64>, vector<8xf64>) -> f64
          %14 = arith.addf %arg6, %13 : f64
          %15 = arith.cmpi slt, %4, %6 : i64
          %16:2 = scf.if %15 -> (index, index) {
            %17 = arith.addi %arg7, %c8 : index
            scf.yield %17, %arg8 : index, index
          } else {
            %17 = arith.cmpi slt, %6, %4 : i64
            %18:2 = scf.if %17 -> (index, index) {
              %19 = arith.addi %arg8, %c8 : index
              scf.yield %arg7, %19 : index, index
            } else {
              %19 = arith.addi %arg7, %c8 : index
              %20 = arith.addi %arg8, %c8 : index
              scf.yield %19, %20 : index, index
            }
            scf.yield %18#0, %18#1 : index, index
          }
          scf.yield %14, %16#0, %16#1 : f64, index, index
        }
        scf.yield %10#0, %10#1, %10#2 : f64, index, index
      }
      scf.yield %8#0, %8#1, %8#2 : f64, index, index
    }
    return %0#0 : f64
  }
  func.func @memref_dot_while_branchless(%arg0: memref<?xi64>, %arg1: memref<?xf64>, %arg2: memref<?xi64>, %arg3: memref<?xf64>, %arg4: index, %arg5: index) -> f64 {
    %c0 = arith.constant 0 : index
    %c7 = arith.constant 7 : index
    %c8 = arith.constant 8 : index
    %cst = arith.constant 0.000000e+00 : f64
    %c9223372036854775807_i64 = arith.constant 9223372036854775807 : i64
    %0:3 = scf.while (%arg6 = %cst, %arg7 = %c0, %arg8 = %c0) : (f64, index, index) -> (f64, index, index) {
      %1 = arith.cmpi slt, %arg7, %arg4 : index
      %2 = arith.cmpi slt, %arg8, %arg5 : index
      %3 = arith.andi %1, %2 : i1
      scf.condition(%3) %arg6, %arg7, %arg8 : f64, index, index
    } do {
    ^bb0(%arg6: f64, %arg7: index, %arg8: index):
      %1 = vector.transfer_read %arg0[%arg7], %c9223372036854775807_i64 : memref<?xi64>, vector<8xi64>
      %2 = vector.transfer_read %arg1[%arg7], %cst : memref<?xf64>, vector<8xf64>
      %3 = vector.transfer_read %arg2[%arg8], %c9223372036854775807_i64 : memref<?xi64>, vector<8xi64>
      %4 = vector.transfer_read %arg3[%arg8], %cst : memref<?xf64>, vector<8xf64>
      %5 = func.call @vector_dot(%1, %2, %3, %4) : (vector<8xi64>, vector<8xf64>, vector<8xi64>, vector<8xf64>) -> f64
      %6 = arith.addf %arg6, %5 : f64
      %7 = vector.extract %1[%c7] : i64 from vector<8xi64>
      %8 = vector.extract %3[%c7] : i64 from vector<8xi64>
      %9 = arith.cmpi sle, %7, %8 : i64
      %10 = arith.extui %9 : i1 to i64
      %11 = arith.index_cast %10 : i64 to index
      %12 = arith.muli %11, %c8 : index
      %13 = arith.addi %arg7, %12 : index
      %14 = arith.cmpi sle, %8, %7 : i64
      %15 = arith.extui %14 : i1 to i64
      %16 = arith.index_cast %15 : i64 to index
      %17 = arith.muli %16, %c8 : index
      %18 = arith.addi %arg8, %17 : index
      scf.yield %6, %13, %18 : f64, index, index
    }
    return %0#0 : f64
  }
  func.func @entry() -> i32 {
    %alloc = memref.alloc() : memref<128xi64>
    %alloc_0 = memref.alloc() : memref<128xf64>
    %alloc_1 = memref.alloc() : memref<128xi64>
    %alloc_2 = memref.alloc() : memref<128xf64>
    %cast = memref.cast %alloc : memref<128xi64> to memref<?xi64>
    %cast_3 = memref.cast %alloc_0 : memref<128xf64> to memref<?xf64>
    %cast_4 = memref.cast %alloc_1 : memref<128xi64> to memref<?xi64>
    %cast_5 = memref.cast %alloc_2 : memref<128xf64> to memref<?xf64>
    %0:2 = call @fill_input_1(%cast, %cast_3, %cast_4, %cast_5) : (memref<?xi64>, memref<?xf64>, memref<?xi64>, memref<?xf64>) -> (index, index)
    %1 = call @memref_dot_simple(%cast, %cast_3, %cast_4, %cast_5, %0#0, %0#1) : (memref<?xi64>, memref<?xf64>, memref<?xi64>, memref<?xf64>, index, index) -> f64
    vector.print %1 : f64
    %2 = call @memref_dot_optimized(%cast, %cast_3, %cast_4, %cast_5, %0#0, %0#1) : (memref<?xi64>, memref<?xf64>, memref<?xi64>, memref<?xf64>, index, index) -> f64
    vector.print %2 : f64
    %3 = call @memref_dot_while(%cast, %cast_3, %cast_4, %cast_5, %0#0, %0#1) : (memref<?xi64>, memref<?xf64>, memref<?xi64>, memref<?xf64>, index, index) -> f64
    vector.print %3 : f64
    %4 = call @memref_dot_while_branchless(%cast, %cast_3, %cast_4, %cast_5, %0#0, %0#1) : (memref<?xi64>, memref<?xf64>, memref<?xi64>, memref<?xf64>, index, index) -> f64
    vector.print %4 : f64
    %5:2 = call @fill_input_2(%cast, %cast_3, %cast_4, %cast_5) : (memref<?xi64>, memref<?xf64>, memref<?xi64>, memref<?xf64>) -> (index, index)
    %6 = call @memref_dot_simple(%cast, %cast_3, %cast_4, %cast_5, %5#0, %5#1) : (memref<?xi64>, memref<?xf64>, memref<?xi64>, memref<?xf64>, index, index) -> f64
    vector.print %6 : f64
    %7 = call @memref_dot_optimized(%cast, %cast_3, %cast_4, %cast_5, %5#0, %5#1) : (memref<?xi64>, memref<?xf64>, memref<?xi64>, memref<?xf64>, index, index) -> f64
    vector.print %7 : f64
    %8 = call @memref_dot_while(%cast, %cast_3, %cast_4, %cast_5, %5#0, %5#1) : (memref<?xi64>, memref<?xf64>, memref<?xi64>, memref<?xf64>, index, index) -> f64
    vector.print %8 : f64
    %9 = call @memref_dot_while_branchless(%cast, %cast_3, %cast_4, %cast_5, %5#0, %5#1) : (memref<?xi64>, memref<?xf64>, memref<?xi64>, memref<?xf64>, index, index) -> f64
    vector.print %9 : f64
    memref.dealloc %alloc : memref<128xi64>
    memref.dealloc %alloc_0 : memref<128xf64>
    memref.dealloc %alloc_1 : memref<128xi64>
    memref.dealloc %alloc_2 : memref<128xf64>
    %c0_i32 = arith.constant 0 : i32
    return %c0_i32 : i32
  }
}

"#,
            generic: r#"#map = affine_map<(d0) -> (d0)>
#map1 = affine_map<(d0) -> ()>
"builtin.module"() ({
  "func.func"() <{function_type = (vector<8xi64>, vector<8xf64>, vector<8xi64>, vector<8xf64>) -> f64, sym_name = "vector_dot"}> ({
  ^bb0(%arg58: vector<8xi64>, %arg59: vector<8xf64>, %arg60: vector<8xi64>, %arg61: vector<8xf64>):
    %126:2 = "x86.avx512.vp2intersect"(%arg58, %arg60) : (vector<8xi64>, vector<8xi64>) -> (vector<8xi1>, vector<8xi1>)
    %127 = "x86.avx512.mask.compress"(%126#0, %arg59) : (vector<8xi1>, vector<8xf64>) -> vector<8xf64>
    %128 = "x86.avx512.mask.compress"(%126#1, %arg61) : (vector<8xi1>, vector<8xf64>) -> vector<8xf64>
    %129 = "arith.constant"() <{value = 0.000000e+00 : f64}> : () -> f64
    %130 = "vector.contract"(%127, %128, %129) <{fastmath = #arith.fastmath<none>, indexing_maps = [#map, #map, #map1], iterator_types = [#vector.iterator_type<reduction>], kind = #vector.kind<add>}> : (vector<8xf64>, vector<8xf64>, f64) -> f64
    "func.return"(%130) : (f64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xi64>, memref<?xf64>, memref<?xi64>, memref<?xf64>) -> (), sym_name = "init_input"}> ({
  ^bb0(%arg54: memref<?xi64>, %arg55: memref<?xf64>, %arg56: memref<?xi64>, %arg57: memref<?xf64>):
    %123 = "arith.constant"() <{value = 0 : index}> : () -> index
    %124 = "arith.constant"() <{value = dense<0.000000e+00> : vector<128xf64>}> : () -> vector<128xf64>
    %125 = "arith.constant"() <{value = dense<9223372036854775807> : vector<128xi64>}> : () -> vector<128xi64>
    "vector.transfer_write"(%125, %arg54, %123) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (vector<128xi64>, memref<?xi64>, index) -> ()
    "vector.transfer_write"(%124, %arg55, %123) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (vector<128xf64>, memref<?xf64>, index) -> ()
    "vector.transfer_write"(%125, %arg56, %123) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (vector<128xi64>, memref<?xi64>, index) -> ()
    "vector.transfer_write"(%124, %arg57, %123) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (vector<128xf64>, memref<?xf64>, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xi64>, memref<?xf64>, memref<?xi64>, memref<?xf64>) -> (index, index), sym_name = "fill_input_1"}> ({
  ^bb0(%arg50: memref<?xi64>, %arg51: memref<?xf64>, %arg52: memref<?xi64>, %arg53: memref<?xf64>):
    "func.call"(%arg50, %arg51, %arg52, %arg53) <{callee = @init_input}> : (memref<?xi64>, memref<?xf64>, memref<?xi64>, memref<?xf64>) -> ()
    %116 = "arith.constant"() <{value = 0 : index}> : () -> index
    %117 = "arith.constant"() <{value = dense<[0, 1, 10, 12, 13, 17, 18, 21, 51, 52, 57, 61, 62, 82, 98, 99]> : vector<16xi64>}> : () -> vector<16xi64>
    %118 = "arith.constant"() <{value = dense<[1.000000e+00, 5.000000e+00, 8.000000e+00, 3.000000e+00, 2.000000e+00, 1.000000e+00, 0.000000e+00, 9.000000e+00, 6.000000e+00, 7.000000e+00, 7.000000e+00, 3.000000e+00, 5.000000e+00, 2.000000e+00, 9.000000e+00, 1.000000e+00]> : vector<16xf64>}> : () -> vector<16xf64>
    %119 = "arith.constant"() <{value = dense<[1, 2, 5, 10, 11, 12, 47, 48, 67, 68, 69, 70, 71, 72, 77, 78, 79, 82, 83, 84, 85, 90, 91, 98]> : vector<24xi64>}> : () -> vector<24xi64>
    %120 = "arith.constant"() <{value = dense<[1.000000e+00, 5.000000e+00, 8.000000e+00, 3.000000e+00, 2.000000e+00, 1.000000e+00, 2.000000e+00, 9.000000e+00, 6.000000e+00, 7.000000e+00, 7.000000e+00, 3.000000e+00, 5.000000e+00, 2.000000e+00, 9.000000e+00, 1.000000e+00, 2.000000e+00, 9.000000e+00, 8.000000e+00, 7.000000e+00, 2.000000e+00, 0.000000e+00, 0.000000e+00, 4.000000e+00]> : vector<24xf64>}> : () -> vector<24xf64>
    "vector.transfer_write"(%117, %arg50, %116) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (vector<16xi64>, memref<?xi64>, index) -> ()
    "vector.transfer_write"(%118, %arg51, %116) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (vector<16xf64>, memref<?xf64>, index) -> ()
    "vector.transfer_write"(%119, %arg52, %116) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (vector<24xi64>, memref<?xi64>, index) -> ()
    "vector.transfer_write"(%120, %arg53, %116) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (vector<24xf64>, memref<?xf64>, index) -> ()
    %121 = "arith.constant"() <{value = 16 : index}> : () -> index
    %122 = "arith.constant"() <{value = 24 : index}> : () -> index
    "func.return"(%121, %122) : (index, index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xi64>, memref<?xf64>, memref<?xi64>, memref<?xf64>) -> (index, index), sym_name = "fill_input_2"}> ({
  ^bb0(%arg46: memref<?xi64>, %arg47: memref<?xf64>, %arg48: memref<?xi64>, %arg49: memref<?xf64>):
    "func.call"(%arg46, %arg47, %arg48, %arg49) <{callee = @init_input}> : (memref<?xi64>, memref<?xf64>, memref<?xi64>, memref<?xf64>) -> ()
    %109 = "arith.constant"() <{value = 0 : index}> : () -> index
    %110 = "arith.constant"() <{value = dense<[0, 1, 3, 5, 6, 7, 8, 9, 51, 52, 57, 61, 62, 63, 65, 66]> : vector<16xi64>}> : () -> vector<16xi64>
    %111 = "arith.constant"() <{value = dense<[1.000000e+00, 5.000000e+00, 8.000000e+00, 3.000000e+00, 2.000000e+00, 1.000000e+00, 2.000000e+00, 9.000000e+00, 6.000000e+00, 7.000000e+00, 7.000000e+00, 3.000000e+00, 5.000000e+00, 2.000000e+00, 9.000000e+00, 1.000000e+00]> : vector<16xf64>}> : () -> vector<16xf64>
    %112 = "arith.constant"() <{value = dense<[6, 7, 11, 12, 15, 17, 19, 21, 30, 31, 33, 34, 37, 39, 40, 41, 42, 44, 45, 46, 47, 48, 49, 50, 62, 63, 64, 65, 66, 67, 68, 69, 70, 77, 78, 79, 81, 82, 89, 99]> : vector<40xi64>}> : () -> vector<40xi64>
    %113 = "arith.constant"() <{value = dense<[1.000000e+00, 5.000000e+00, 8.000000e+00, 3.000000e+00, 2.000000e+00, 1.000000e+00, 2.000000e+00, 9.000000e+00, 6.000000e+00, 7.000000e+00, 7.000000e+00, 3.000000e+00, 5.000000e+00, 2.000000e+00, 9.000000e+00, 1.000000e+00, 2.000000e+00, 9.000000e+00, 8.000000e+00, 7.000000e+00, 2.000000e+00, 1.000000e+00, 2.000000e+00, 4.000000e+00, 4.000000e+00, 5.000000e+00, 8.000000e+00, 8.000000e+00, 2.000000e+00, 3.000000e+00, 5.000000e+00, 1.000000e+00, 8.000000e+00, 6.000000e+00, 6.000000e+00, 4.000000e+00, 3.000000e+00, 8.000000e+00, 9.000000e+00, 2.000000e+00]> : vector<40xf64>}> : () -> vector<40xf64>
    "vector.transfer_write"(%110, %arg46, %109) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (vector<16xi64>, memref<?xi64>, index) -> ()
    "vector.transfer_write"(%111, %arg47, %109) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (vector<16xf64>, memref<?xf64>, index) -> ()
    "vector.transfer_write"(%112, %arg48, %109) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (vector<40xi64>, memref<?xi64>, index) -> ()
    "vector.transfer_write"(%113, %arg49, %109) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (vector<40xf64>, memref<?xf64>, index) -> ()
    %114 = "arith.constant"() <{value = 16 : index}> : () -> index
    %115 = "arith.constant"() <{value = 40 : index}> : () -> index
    "func.return"(%114, %115) : (index, index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xi64>, memref<?xf64>, memref<?xi64>, memref<?xf64>, index, index) -> f64, sym_name = "memref_dot_simple"}> ({
  ^bb0(%arg36: memref<?xi64>, %arg37: memref<?xf64>, %arg38: memref<?xi64>, %arg39: memref<?xf64>, %arg40: index, %arg41: index):
    %97 = "arith.constant"() <{value = 0 : index}> : () -> index
    %98 = "arith.constant"() <{value = 8 : index}> : () -> index
    %99 = "arith.constant"() <{value = 0.000000e+00 : f64}> : () -> f64
    %100 = "arith.constant"() <{value = 9223372036854775807 : i64}> : () -> i64
    %101 = "scf.for"(%97, %arg40, %98, %99) ({
    ^bb0(%arg42: index, %arg43: f64):
      %102 = "vector.transfer_read"(%arg36, %arg42, %100) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (memref<?xi64>, index, i64) -> vector<8xi64>
      %103 = "vector.transfer_read"(%arg37, %arg42, %99) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (memref<?xf64>, index, f64) -> vector<8xf64>
      %104 = "scf.for"(%97, %arg41, %98, %arg43) ({
      ^bb0(%arg44: index, %arg45: f64):
        %105 = "vector.transfer_read"(%arg38, %arg44, %100) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (memref<?xi64>, index, i64) -> vector<8xi64>
        %106 = "vector.transfer_read"(%arg39, %arg44, %99) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (memref<?xf64>, index, f64) -> vector<8xf64>
        %107 = "func.call"(%102, %103, %105, %106) <{callee = @vector_dot}> : (vector<8xi64>, vector<8xf64>, vector<8xi64>, vector<8xf64>) -> f64
        %108 = "arith.addf"(%arg45, %107) <{fastmath = #arith.fastmath<none>}> : (f64, f64) -> f64
        "scf.yield"(%108) : (f64) -> ()
      }) : (index, index, index, f64) -> f64
      "scf.yield"(%104) : (f64) -> ()
    }) : (index, index, index, f64) -> f64
    "func.return"(%101) : (f64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xi64>, memref<?xf64>, memref<?xi64>, memref<?xf64>, index, index) -> f64, sym_name = "memref_dot_optimized"}> ({
  ^bb0(%arg24: memref<?xi64>, %arg25: memref<?xf64>, %arg26: memref<?xi64>, %arg27: memref<?xf64>, %arg28: index, %arg29: index):
    %79 = "arith.constant"() <{value = 0 : index}> : () -> index
    %80 = "arith.constant"() <{value = 7 : index}> : () -> index
    %81 = "arith.constant"() <{value = 8 : index}> : () -> index
    %82 = "arith.constant"() <{value = 0.000000e+00 : f64}> : () -> f64
    %83 = "arith.constant"() <{value = 9223372036854775807 : i64}> : () -> i64
    %84:2 = "scf.for"(%79, %arg28, %81, %82, %79) ({
    ^bb0(%arg30: index, %arg31: f64, %arg32: index):
      %85 = "vector.transfer_read"(%arg24, %arg30, %83) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (memref<?xi64>, index, i64) -> vector<8xi64>
      %86 = "vector.extract"(%85, %79) <{static_position = array<i64: -9223372036854775808>}> : (vector<8xi64>, index) -> i64
      %87:2 = "scf.for"(%arg32, %arg29, %81, %arg31, %arg32) ({
      ^bb0(%arg33: index, %arg34: f64, %arg35: index):
        %88 = "vector.transfer_read"(%arg26, %arg33, %83) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (memref<?xi64>, index, i64) -> vector<8xi64>
        %89 = "vector.extract"(%88, %80) <{static_position = array<i64: -9223372036854775808>}> : (vector<8xi64>, index) -> i64
        %90 = "arith.cmpi"(%89, %86) <{predicate = 2 : i64}> : (i64, i64) -> i1
        %91:2 = "scf.if"(%90) ({
          %96 = "arith.addi"(%arg35, %81) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
          "scf.yield"(%arg34, %96) : (f64, index) -> ()
        }, {
          %92 = "vector.transfer_read"(%arg25, %arg30, %82) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (memref<?xf64>, index, f64) -> vector<8xf64>
          %93 = "vector.transfer_read"(%arg27, %arg33, %82) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (memref<?xf64>, index, f64) -> vector<8xf64>
          %94 = "func.call"(%85, %92, %88, %93) <{callee = @vector_dot}> : (vector<8xi64>, vector<8xf64>, vector<8xi64>, vector<8xf64>) -> f64
          %95 = "arith.addf"(%arg34, %94) <{fastmath = #arith.fastmath<none>}> : (f64, f64) -> f64
          "scf.yield"(%95, %arg35) : (f64, index) -> ()
        }) : (i1) -> (f64, index)
        "scf.yield"(%91#0, %91#1) : (f64, index) -> ()
      }) : (index, index, index, f64, index) -> (f64, index)
      "scf.yield"(%87#0, %87#1) : (f64, index) -> ()
    }) : (index, index, index, f64, index) -> (f64, index)
    "func.return"(%84#0) : (f64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xi64>, memref<?xf64>, memref<?xi64>, memref<?xf64>, index, index) -> f64, sym_name = "memref_dot_while"}> ({
  ^bb0(%arg12: memref<?xi64>, %arg13: memref<?xf64>, %arg14: memref<?xi64>, %arg15: memref<?xf64>, %arg16: index, %arg17: index):
    %46 = "arith.constant"() <{value = 0 : index}> : () -> index
    %47 = "arith.constant"() <{value = 7 : index}> : () -> index
    %48 = "arith.constant"() <{value = 8 : index}> : () -> index
    %49 = "arith.constant"() <{value = 0.000000e+00 : f64}> : () -> f64
    %50 = "arith.constant"() <{value = 9223372036854775807 : i64}> : () -> i64
    %51:3 = "scf.while"(%49, %46, %46) ({
    ^bb0(%arg21: f64, %arg22: index, %arg23: index):
      %76 = "arith.cmpi"(%arg22, %arg16) <{predicate = 2 : i64}> : (index, index) -> i1
      %77 = "arith.cmpi"(%arg23, %arg17) <{predicate = 2 : i64}> : (index, index) -> i1
      %78 = "arith.andi"(%76, %77) : (i1, i1) -> i1
      "scf.condition"(%78, %arg21, %arg22, %arg23) : (i1, f64, index, index) -> ()
    }, {
    ^bb0(%arg18: f64, %arg19: index, %arg20: index):
      %52 = "vector.transfer_read"(%arg12, %arg19, %50) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (memref<?xi64>, index, i64) -> vector<8xi64>
      %53 = "vector.transfer_read"(%arg14, %arg20, %50) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (memref<?xi64>, index, i64) -> vector<8xi64>
      %54 = "vector.extract"(%52, %46) <{static_position = array<i64: -9223372036854775808>}> : (vector<8xi64>, index) -> i64
      %55 = "vector.extract"(%52, %47) <{static_position = array<i64: -9223372036854775808>}> : (vector<8xi64>, index) -> i64
      %56 = "vector.extract"(%53, %46) <{static_position = array<i64: -9223372036854775808>}> : (vector<8xi64>, index) -> i64
      %57 = "vector.extract"(%53, %47) <{static_position = array<i64: -9223372036854775808>}> : (vector<8xi64>, index) -> i64
      %58 = "arith.cmpi"(%57, %54) <{predicate = 2 : i64}> : (i64, i64) -> i1
      %59:3 = "scf.if"(%58) ({
        %75 = "arith.addi"(%arg20, %48) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
        "scf.yield"(%arg18, %arg19, %75) : (f64, index, index) -> ()
      }, {
        %60 = "arith.cmpi"(%55, %56) <{predicate = 2 : i64}> : (i64, i64) -> i1
        %61:3 = "scf.if"(%60) ({
          %74 = "arith.addi"(%arg19, %48) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
          "scf.yield"(%arg18, %74, %arg20) : (f64, index, index) -> ()
        }, {
          %62 = "vector.transfer_read"(%arg13, %arg19, %49) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (memref<?xf64>, index, f64) -> vector<8xf64>
          %63 = "vector.transfer_read"(%arg15, %arg20, %49) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (memref<?xf64>, index, f64) -> vector<8xf64>
          %64 = "func.call"(%52, %62, %53, %63) <{callee = @vector_dot}> : (vector<8xi64>, vector<8xf64>, vector<8xi64>, vector<8xf64>) -> f64
          %65 = "arith.addf"(%arg18, %64) <{fastmath = #arith.fastmath<none>}> : (f64, f64) -> f64
          %66 = "arith.cmpi"(%55, %57) <{predicate = 2 : i64}> : (i64, i64) -> i1
          %67:2 = "scf.if"(%66) ({
            %73 = "arith.addi"(%arg19, %48) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
            "scf.yield"(%73, %arg20) : (index, index) -> ()
          }, {
            %68 = "arith.cmpi"(%57, %55) <{predicate = 2 : i64}> : (i64, i64) -> i1
            %69:2 = "scf.if"(%68) ({
              %72 = "arith.addi"(%arg20, %48) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
              "scf.yield"(%arg19, %72) : (index, index) -> ()
            }, {
              %70 = "arith.addi"(%arg19, %48) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
              %71 = "arith.addi"(%arg20, %48) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
              "scf.yield"(%70, %71) : (index, index) -> ()
            }) : (i1) -> (index, index)
            "scf.yield"(%69#0, %69#1) : (index, index) -> ()
          }) : (i1) -> (index, index)
          "scf.yield"(%65, %67#0, %67#1) : (f64, index, index) -> ()
        }) : (i1) -> (f64, index, index)
        "scf.yield"(%61#0, %61#1, %61#2) : (f64, index, index) -> ()
      }) : (i1) -> (f64, index, index)
      "scf.yield"(%59#0, %59#1, %59#2) : (f64, index, index) -> ()
    }) : (f64, index, index) -> (f64, index, index)
    "func.return"(%51#0) : (f64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xi64>, memref<?xf64>, memref<?xi64>, memref<?xf64>, index, index) -> f64, sym_name = "memref_dot_while_branchless"}> ({
  ^bb0(%arg0: memref<?xi64>, %arg1: memref<?xf64>, %arg2: memref<?xi64>, %arg3: memref<?xf64>, %arg4: index, %arg5: index):
    %19 = "arith.constant"() <{value = 0 : index}> : () -> index
    %20 = "arith.constant"() <{value = 7 : index}> : () -> index
    %21 = "arith.constant"() <{value = 8 : index}> : () -> index
    %22 = "arith.constant"() <{value = 0.000000e+00 : f64}> : () -> f64
    %23 = "arith.constant"() <{value = 9223372036854775807 : i64}> : () -> i64
    %24:3 = "scf.while"(%22, %19, %19) ({
    ^bb0(%arg9: f64, %arg10: index, %arg11: index):
      %43 = "arith.cmpi"(%arg10, %arg4) <{predicate = 2 : i64}> : (index, index) -> i1
      %44 = "arith.cmpi"(%arg11, %arg5) <{predicate = 2 : i64}> : (index, index) -> i1
      %45 = "arith.andi"(%43, %44) : (i1, i1) -> i1
      "scf.condition"(%45, %arg9, %arg10, %arg11) : (i1, f64, index, index) -> ()
    }, {
    ^bb0(%arg6: f64, %arg7: index, %arg8: index):
      %25 = "vector.transfer_read"(%arg0, %arg7, %23) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (memref<?xi64>, index, i64) -> vector<8xi64>
      %26 = "vector.transfer_read"(%arg1, %arg7, %22) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (memref<?xf64>, index, f64) -> vector<8xf64>
      %27 = "vector.transfer_read"(%arg2, %arg8, %23) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (memref<?xi64>, index, i64) -> vector<8xi64>
      %28 = "vector.transfer_read"(%arg3, %arg8, %22) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (memref<?xf64>, index, f64) -> vector<8xf64>
      %29 = "func.call"(%25, %26, %27, %28) <{callee = @vector_dot}> : (vector<8xi64>, vector<8xf64>, vector<8xi64>, vector<8xf64>) -> f64
      %30 = "arith.addf"(%arg6, %29) <{fastmath = #arith.fastmath<none>}> : (f64, f64) -> f64
      %31 = "vector.extract"(%25, %20) <{static_position = array<i64: -9223372036854775808>}> : (vector<8xi64>, index) -> i64
      %32 = "vector.extract"(%27, %20) <{static_position = array<i64: -9223372036854775808>}> : (vector<8xi64>, index) -> i64
      %33 = "arith.cmpi"(%31, %32) <{predicate = 3 : i64}> : (i64, i64) -> i1
      %34 = "arith.extui"(%33) : (i1) -> i64
      %35 = "arith.index_cast"(%34) : (i64) -> index
      %36 = "arith.muli"(%35, %21) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %37 = "arith.addi"(%arg7, %36) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %38 = "arith.cmpi"(%32, %31) <{predicate = 3 : i64}> : (i64, i64) -> i1
      %39 = "arith.extui"(%38) : (i1) -> i64
      %40 = "arith.index_cast"(%39) : (i64) -> index
      %41 = "arith.muli"(%40, %21) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %42 = "arith.addi"(%arg8, %41) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      "scf.yield"(%30, %37, %42) : (f64, index, index) -> ()
    }) : (f64, index, index) -> (f64, index, index)
    "func.return"(%24#0) : (f64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> i32, sym_name = "entry"}> ({
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<128xi64>
    %1 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<128xf64>
    %2 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<128xi64>
    %3 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<128xf64>
    %4 = "memref.cast"(%0) : (memref<128xi64>) -> memref<?xi64>
    %5 = "memref.cast"(%1) : (memref<128xf64>) -> memref<?xf64>
    %6 = "memref.cast"(%2) : (memref<128xi64>) -> memref<?xi64>
    %7 = "memref.cast"(%3) : (memref<128xf64>) -> memref<?xf64>
    %8:2 = "func.call"(%4, %5, %6, %7) <{callee = @fill_input_1}> : (memref<?xi64>, memref<?xf64>, memref<?xi64>, memref<?xf64>) -> (index, index)
    %9 = "func.call"(%4, %5, %6, %7, %8#0, %8#1) <{callee = @memref_dot_simple}> : (memref<?xi64>, memref<?xf64>, memref<?xi64>, memref<?xf64>, index, index) -> f64
    "vector.print"(%9) <{punctuation = #vector.punctuation<newline>}> : (f64) -> ()
    %10 = "func.call"(%4, %5, %6, %7, %8#0, %8#1) <{callee = @memref_dot_optimized}> : (memref<?xi64>, memref<?xf64>, memref<?xi64>, memref<?xf64>, index, index) -> f64
    "vector.print"(%10) <{punctuation = #vector.punctuation<newline>}> : (f64) -> ()
    %11 = "func.call"(%4, %5, %6, %7, %8#0, %8#1) <{callee = @memref_dot_while}> : (memref<?xi64>, memref<?xf64>, memref<?xi64>, memref<?xf64>, index, index) -> f64
    "vector.print"(%11) <{punctuation = #vector.punctuation<newline>}> : (f64) -> ()
    %12 = "func.call"(%4, %5, %6, %7, %8#0, %8#1) <{callee = @memref_dot_while_branchless}> : (memref<?xi64>, memref<?xf64>, memref<?xi64>, memref<?xf64>, index, index) -> f64
    "vector.print"(%12) <{punctuation = #vector.punctuation<newline>}> : (f64) -> ()
    %13:2 = "func.call"(%4, %5, %6, %7) <{callee = @fill_input_2}> : (memref<?xi64>, memref<?xf64>, memref<?xi64>, memref<?xf64>) -> (index, index)
    %14 = "func.call"(%4, %5, %6, %7, %13#0, %13#1) <{callee = @memref_dot_simple}> : (memref<?xi64>, memref<?xf64>, memref<?xi64>, memref<?xf64>, index, index) -> f64
    "vector.print"(%14) <{punctuation = #vector.punctuation<newline>}> : (f64) -> ()
    %15 = "func.call"(%4, %5, %6, %7, %13#0, %13#1) <{callee = @memref_dot_optimized}> : (memref<?xi64>, memref<?xf64>, memref<?xi64>, memref<?xf64>, index, index) -> f64
    "vector.print"(%15) <{punctuation = #vector.punctuation<newline>}> : (f64) -> ()
    %16 = "func.call"(%4, %5, %6, %7, %13#0, %13#1) <{callee = @memref_dot_while}> : (memref<?xi64>, memref<?xf64>, memref<?xi64>, memref<?xf64>, index, index) -> f64
    "vector.print"(%16) <{punctuation = #vector.punctuation<newline>}> : (f64) -> ()
    %17 = "func.call"(%4, %5, %6, %7, %13#0, %13#1) <{callee = @memref_dot_while_branchless}> : (memref<?xi64>, memref<?xf64>, memref<?xi64>, memref<?xf64>, index, index) -> f64
    "vector.print"(%17) <{punctuation = #vector.punctuation<newline>}> : (f64) -> ()
    "memref.dealloc"(%0) : (memref<128xi64>) -> ()
    "memref.dealloc"(%1) : (memref<128xf64>) -> ()
    "memref.dealloc"(%2) : (memref<128xi64>) -> ()
    "memref.dealloc"(%3) : (memref<128xf64>) -> ()
    %18 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    "func.return"(%18) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
