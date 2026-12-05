#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `x86.amx.tile_load`: tile load operation
///
/// Loads a tile from memory defined by a `base` and `indices`, with the
/// shape defined by the 2-dim vector type of the result.
/// The tile's rows are populated by reading contiguous elements starting
/// at the `base`. For each tile row, the `base` is incremented by `stride`
/// number of elements.
///
/// The tile is loaded using the following indexing scheme:
///
/// ```text
/// for row in enumerate(tile_rows):
///   mem_row = base[i0, i1, ..., iN + row * stride]
///   for col in enumerate(tile_cols):
///     tile[row, col] = mem_row[col]
/// ```
///
/// If the `stride` is not provided, then the `base` buffer must be at least
/// 2-dimensional, and the `stride` is automatically inferred and corresponds
/// to the stride of the buffer's second innermost dimension.
///
/// The operation is eventually lowered into the "tileloadd" instruction
/// with the corresponding tile configuration.
///
/// With the write memory effect, each `x86.amx.tile_load` operation serves as
/// a compilation hint to use a separate tile register.
///
/// Example:
///
/// ```mlir
///   // Tile load from a 2-D memref with implicit stride.
///   %0 = x86.amx.tile_load %arg0[%c0, %c0] : memref<?x?xi8> into !x86.amx.tile<16x64xi8>
///
///   // Tile load from a 1-D memref with explicit stride.
///   %0 = x86.amx.tile_load %arg0[%c0], %stride : memref<?xi8> into !x86.amx.tile<16x64xi8>
/// ```
#[mlir::op(
    "x86.amx.tile_load",
    verifier,
    format = "$base `[` $indices `]` (`,` $stride^)? attr-dict`:` type($base) `into` qualified(type($res))",
    results(res),
    traits(
        AttrSizedOperandSegments,
        X86IntrinsicOp
    ),
    effects(
        write(op),
        read(operand = 0)
    ),
    types(
        "base" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "indices" = Tp::Index,
        "stride" = Tp::Index,
        "res" = Tp::And(&[
            Tp::Dialect("x86.amx.tile"),
            Tp::Elem(&Tp::Or(&[
                Tp::Float(FloatKind::F32),
                Tp::Float(FloatKind::F16),
                Tp::Float(FloatKind::BF16),
                Tp::Int(
                    Some(32),
                    Some(Sign::Signless)
                ),
                Tp::Int(
                    Some(8),
                    Some(Sign::Signless)
                ),
                Tp::Float(FloatKind::F8E4M3FN),
                Tp::Float(FloatKind::F8E5M2)
            ]))
        ])
    )
)]
pub struct TileLoadOp<'a> {
    #[slot(base_ty)]
    pub base: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[slot(stride_ty)]
    pub stride: Vec<ValueId>,
    pub base_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
    #[dtype(is = index)]
    pub stride_ty: Type<'a>,
    #[dtype(strip = "x86.amx.tile")]
    pub res: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for TileLoadOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            if let Some((rank, _)) = crate::op::index_count_mismatch(ssa, op, 0, 1) {
                return Err(alloc::format!("requires {rank} indices"));
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept amx_tile_load_accept_0 {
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
        accept amx_tile_load_cover_0 {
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
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, memref<?xbf16>, memref<?x?xbf16>, memref<?x?xbf16, strided<[64, 1]>>) -> (), sym_name = "tloadstore"}> ({
  ^bb0(%arg0: index, %arg1: memref<?xbf16>, %arg2: memref<?x?xbf16>, %arg3: memref<?x?xbf16, strided<[64, 1]>>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 64 : index}> : () -> index
    %2 = "x86.amx.tile_load"(%arg1, %0, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 1>}> : (memref<?xbf16>, index, index) -> !x86.amx.tile<16x32xbf16>
    %3 = "x86.amx.tile_load"(%arg2, %0, %0, %arg0) <{operandSegmentSizes = array<i32: 1, 2, 1>}> : (memref<?x?xbf16>, index, index, index) -> !x86.amx.tile<16x32xbf16>
    %4 = "x86.amx.tile_load"(%arg3, %0, %0) <{operandSegmentSizes = array<i32: 1, 2, 0>}> : (memref<?x?xbf16, strided<[64, 1]>>, index, index) -> !x86.amx.tile<16x32xbf16>
    "x86.amx.tile_store"(%arg1, %0, %4, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 1, 1>}> : (memref<?xbf16>, index, !x86.amx.tile<16x32xbf16>, index) -> ()
    "x86.amx.tile_store"(%arg2, %0, %0, %2, %arg0) <{operandSegmentSizes = array<i32: 1, 2, 1, 1>}> : (memref<?x?xbf16>, index, index, !x86.amx.tile<16x32xbf16>, index) -> ()
    "x86.amx.tile_store"(%arg3, %0, %0, %3) <{operandSegmentSizes = array<i32: 1, 2, 1, 0>}> : (memref<?x?xbf16, strided<[64, 1]>>, index, index, !x86.amx.tile<16x32xbf16>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify amx_tile_load_cover_1 {
            input: r#""builtin.module"() ({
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
      %8 = "x86.amx.tile_load"(%arg0) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<2x32x32xbf16>) -> !x86.amx.tile<16x32xbf16>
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
            error: r#"'x86.amx.tile_load' op requires 3 indices"#,
        }
    }
}
