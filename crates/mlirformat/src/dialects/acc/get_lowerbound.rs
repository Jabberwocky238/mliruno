#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.get_lowerbound`: Extract lowerbound from OpenACC data bounds.
///
/// This operation extracts the lowerbound value from an `acc.bounds` value.
/// If the data bounds does not have a lowerbound specified, it means it is zero.
///
/// Example:
/// ```mlir
/// %lb = acc.get_lowerbound %bounds : (!acc.data_bounds_ty) -> index
/// ```
#[mlir::op(
    "acc.get_lowerbound",
    format = "$bounds attr-dict `:` `(` type($bounds) `)` `->` type($result)",
    results(result),
    effects(),
    kinds(results = [K::Index]),
    types(
        "bounds" = Tp::Dialect("acc.data_bounds_ty"),
        "result" = Tp::Index
    )
)]
pub struct GetLowerboundOp<'a> {
    #[slot(bounds_ty)]
    pub bounds: ValueId,
    #[dtype(is = "!acc.data_bounds_ty")]
    pub bounds_ty: Type<'a>,
    #[dtype(is = index)]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept get_lowerbound_accept_0 {
            input: r#"acc.private.recipe @privatization_memref_slice : memref<10x10xf32> init {
^bb0(%arg0: memref<10x10xf32>, %bounds0: !acc.data_bounds_ty, %bounds1: !acc.data_bounds_ty):

  %lb0 = acc.get_lowerbound %bounds0 : (!acc.data_bounds_ty) -> index
  %extent0 = acc.get_extent %bounds0 : (!acc.data_bounds_ty) -> index
  %stride0 = acc.get_stride %bounds0 : (!acc.data_bounds_ty) -> index

  %lb1 = acc.get_lowerbound %bounds1 : (!acc.data_bounds_ty) -> index
  %extent1 = acc.get_extent %bounds1 : (!acc.data_bounds_ty) -> index
  %stride1 = acc.get_stride %bounds1 : (!acc.data_bounds_ty) -> index

  %slice_alloc = memref.alloca(%extent1, %extent0) : memref<?x?xf32>

  %c0 = arith.constant 0 : index
  %c10 = arith.constant 10 : index
  %c1 = arith.constant 1 : index

  %lb1_scaled = arith.muli %lb1, %c10 : index  // lb1 * 10
  %lb0_scaled = arith.muli %lb0, %c1 : index   // lb0 * 1
  %total_offset = arith.addi %lb1_scaled, %lb0_scaled : index  // lb1*10 + lb0*1
  %neg_offset = arith.subi %c0, %total_offset : index  // -(lb1*10 + lb0*1)

  %adjusted_view = memref.reinterpret_cast %slice_alloc to
    offset: [%neg_offset], sizes: [10, 10], strides: [%c10, %c1]
    : memref<?x?xf32> to memref<10x10xf32, strided<[?, ?], offset: ?>>

  %result = memref.cast %adjusted_view : memref<10x10xf32, strided<[?, ?], offset: ?>> to memref<10x10xf32>

  acc.yield %result : memref<10x10xf32>
}
"#,
            custom: r#"module {
  acc.private.recipe @privatization_memref_slice : memref<10x10xf32> init {
  ^bb0(%arg0: memref<10x10xf32>, %arg1: !acc.data_bounds_ty, %arg2: !acc.data_bounds_ty):
    %0 = acc.get_lowerbound %arg1 : (!acc.data_bounds_ty) -> index
    %1 = acc.get_extent %arg1 : (!acc.data_bounds_ty) -> index
    %2 = acc.get_stride %arg1 : (!acc.data_bounds_ty) -> index
    %3 = acc.get_lowerbound %arg2 : (!acc.data_bounds_ty) -> index
    %4 = acc.get_extent %arg2 : (!acc.data_bounds_ty) -> index
    %5 = acc.get_stride %arg2 : (!acc.data_bounds_ty) -> index
    %alloca = memref.alloca(%4, %1) : memref<?x?xf32>
    %c0 = arith.constant 0 : index
    %c10 = arith.constant 10 : index
    %c1 = arith.constant 1 : index
    %6 = arith.muli %3, %c10 : index
    %7 = arith.muli %0, %c1 : index
    %8 = arith.addi %6, %7 : index
    %9 = arith.subi %c0, %8 : index
    %reinterpret_cast = memref.reinterpret_cast %alloca to offset: [%9], sizes: [10, 10], strides: [%c10, %c1] : memref<?x?xf32> to memref<10x10xf32, strided<[?, ?], offset: ?>>
    %cast = memref.cast %reinterpret_cast : memref<10x10xf32, strided<[?, ?], offset: ?>> to memref<10x10xf32>
    acc.yield %cast : memref<10x10xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.private.recipe"() <{sym_name = "privatization_memref_slice", type = memref<10x10xf32>}> ({
  ^bb0(%arg0: memref<10x10xf32>, %arg1: !acc.data_bounds_ty, %arg2: !acc.data_bounds_ty):
    %0 = "acc.get_lowerbound"(%arg1) : (!acc.data_bounds_ty) -> index
    %1 = "acc.get_extent"(%arg1) : (!acc.data_bounds_ty) -> index
    %2 = "acc.get_stride"(%arg1) : (!acc.data_bounds_ty) -> index
    %3 = "acc.get_lowerbound"(%arg2) : (!acc.data_bounds_ty) -> index
    %4 = "acc.get_extent"(%arg2) : (!acc.data_bounds_ty) -> index
    %5 = "acc.get_stride"(%arg2) : (!acc.data_bounds_ty) -> index
    %6 = "memref.alloca"(%4, %1) <{operandSegmentSizes = array<i32: 2, 0>}> : (index, index) -> memref<?x?xf32>
    %7 = "arith.constant"() <{value = 0 : index}> : () -> index
    %8 = "arith.constant"() <{value = 10 : index}> : () -> index
    %9 = "arith.constant"() <{value = 1 : index}> : () -> index
    %10 = "arith.muli"(%3, %8) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
    %11 = "arith.muli"(%0, %9) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
    %12 = "arith.addi"(%10, %11) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
    %13 = "arith.subi"(%7, %12) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
    %14 = "memref.reinterpret_cast"(%6, %13, %8, %9) <{operandSegmentSizes = array<i32: 1, 1, 0, 2>, static_offsets = array<i64: -9223372036854775808>, static_sizes = array<i64: 10, 10>, static_strides = array<i64: -9223372036854775808, -9223372036854775808>}> : (memref<?x?xf32>, index, index, index) -> memref<10x10xf32, strided<[?, ?], offset: ?>>
    %15 = "memref.cast"(%14) : (memref<10x10xf32, strided<[?, ?], offset: ?>>) -> memref<10x10xf32>
    "acc.yield"(%15) : (memref<10x10xf32>) -> ()
  }, {
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
