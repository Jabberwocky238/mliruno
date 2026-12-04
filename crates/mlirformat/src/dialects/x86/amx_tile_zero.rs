#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `x86.amx.tile_zero`: tile zero operation
///
/// Zeroes the destination tile, with the shape defined by the 2-dim
/// vector type of the result.
///
/// The operation is eventually lowered into the "tilezero" instruction
/// with the corresponding tile configuration.
///
/// With the write memory effect, each `x86.amx.tile_zero` operation serves as
/// a compilation hint to use a separate tile register.
///
/// Example:
///
/// ```mlir
///   %0 = x86.amx.tile_zero : !x86.amx.tile<16x16xbf16>
/// ```
#[mlir::op(
    "x86.amx.tile_zero",
    format = "attr-dict `:` qualified(type($res))",
    results(res),
    traits(X86IntrinsicOp),
    effects(write(op)),
    types("res" = Tp::And(&[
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
    ]))
)]
pub struct TileZeroOp<'a> {
    #[dtype(strip = "x86.amx.tile")]
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept amx_tile_zero_accept_0 {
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
    }
}
