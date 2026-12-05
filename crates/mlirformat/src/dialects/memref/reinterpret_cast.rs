#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `memref.reinterpret_cast`: memref reinterpret cast operation
///
/// Modify offset, sizes and strides of an unranked/ranked memref.
///
/// Example 1:
///
/// Consecutive `reinterpret_cast` operations on memref's with static
/// dimensions.
///
/// We distinguish between *underlying memory* — the sequence of elements as
/// they appear in the contiguous memory of the memref — and the
/// *strided memref*, which refers to the underlying memory interpreted
/// according to specified offsets, sizes, and strides.
///
/// ```mlir
/// %result1 = memref.reinterpret_cast %arg0 to
///   offset: [9],
///   sizes: [4, 4],
///   strides: [16, 2]
/// : memref<8x8xf32, strided<[8, 1], offset: 0>> to
///   memref<4x4xf32, strided<[16, 2], offset: 9>>
///
/// %result2 = memref.reinterpret_cast %result1 to
///   offset: [0],
///   sizes: [2, 2],
///   strides: [4, 2]
/// : memref<4x4xf32, strided<[16, 2], offset: 9>> to
///   memref<2x2xf32, strided<[4, 2], offset: 0>>
/// ```
///
/// The underlying memory of `%arg0` consists of a linear sequence of integers
/// from 1 to 64. Its memref has the following 8x8 elements:
///
/// ```mlir
/// [[1,  2,  3,  4,  5,  6,  7,  8],
/// [9,  10, 11, 12, 13, 14, 15, 16],
/// [17, 18, 19, 20, 21, 22, 23, 24],
/// [25, 26, 27, 28, 29, 30, 31, 32],
/// [33, 34, 35, 36, 37, 38, 39, 40],
/// [41, 42, 43, 44, 45, 46, 47, 48],
/// [49, 50, 51, 52, 53, 54, 55, 56],
/// [57, 58, 59, 60, 61, 62, 63, 64]]
/// ```
///
/// Following the first `reinterpret_cast`, the strided memref elements
/// of `%result1` are:
///
/// ```mlir
/// [[10, 12, 14, 16],
/// [26, 28, 30, 32],
/// [42, 44, 46, 48],
/// [58, 60, 62, 64]]
/// ```
///
/// Note: The offset and strides are relative to the underlying memory of
/// `%arg0`.
///
/// The second `reinterpret_cast` results in the following strided memref
/// for `%result2`:
///
/// ```mlir
/// [[1, 3],
/// [5, 7]]
/// ```
///
/// Notice that it does not matter if you use %result1 or %arg0 as a source
/// for the second `reinterpret_cast` operation. Only the underlying memory
/// pointers will be reused.
///
/// The offset and stride are relative to the base underlying memory of the
/// memref, starting at 1, not at 10 as seen in the output of `%result1`.
/// This behavior contrasts with the `subview` operator, where values are
/// relative to the strided memref (refer to `subview` examples).
/// Consequently, the second `reinterpret_cast` behaves as if `%arg0` were
/// passed directly as its argument.
///
/// Example 2:
/// ```mlir
/// memref.reinterpret_cast %ranked to
///   offset: [0],
///   sizes: [%size0, 10],
///   strides: [1, %stride1]
/// : memref<?x?xf32> to memref<?x10xf32, strided<[1, ?], offset: 0>>
///
/// memref.reinterpret_cast %unranked to
///   offset: [%offset],
///   sizes: [%size0, %size1],
///   strides: [%stride0, %stride1]
/// : memref<*xf32> to memref<?x?xf32, strided<[?, ?], offset: ?>>
/// ```
///
/// This operation creates a new memref descriptor using the base of the
/// source and applying the input arguments to the other metadata.
/// In other words:
/// ```mlir
/// %dst = memref.reinterpret_cast %src to
///   offset: [%offset],
///   sizes: [%sizes],
///   strides: [%strides] :
///   memref<*xf32> to memref<?x?xf32, strided<[?, ?], offset: ?>>
/// ```
/// means that `%dst`'s descriptor will be:
/// ```mlir
/// %dst.base = %src.base
/// %dst.aligned = %src.aligned
/// %dst.offset = %offset
/// %dst.sizes = %sizes
/// %dst.strides = %strides
/// ```
#[mlir::op(
    "memref.reinterpret_cast",
    asm_name = "reinterpret_cast",
    format = "$source `to` `offset` `` `:` custom<DynamicIndexList>($offsets, $static_offsets) `` `,` `sizes` `` `:` custom<DynamicIndexList>($sizes, $static_sizes) `` `,` `strides` `` `:` custom<DynamicIndexList>($strides, $static_strides) attr-dict `:` type($source) `to` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        AttrSizedOperandSegments,
        ConditionallySpeculatable,
        MemRefsNormalizable
    ),
    effects(),
    ods(
        "static_offsets" = C::DenseArray {
            elem: Elem::Int(64),
            order: None,
            min: None
        },
        "static_sizes" = C::DenseArray {
            elem: Elem::Int(64),
            order: None,
            min: None
        },
        "static_strides" = C::DenseArray {
            elem: Elem::Int(64),
            order: None,
            min: None
        }
    ),
    kinds(results = [K::MemRef]),
    types(
        "source" = Tp::And(&[
            Tp::BaseMemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "offsets" = Tp::Index,
        "sizes" = Tp::Index,
        "strides" = Tp::Index,
        "result" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct ReinterpretCastOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(offsets_ty)]
    pub offsets: Vec<ValueId>,
    #[slot(sizes_ty)]
    pub sizes: Vec<ValueId>,
    #[slot(strides_ty)]
    pub strides: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub static_offsets: Attribute<'a>,
    #[attr(dense = "i64")]
    pub static_sizes: Attribute<'a>,
    #[attr(dense = "i64")]
    pub static_strides: Attribute<'a>,
    pub source_ty: Type<'a>,
    #[dtype(is = index)]
    pub offsets_ty: Type<'a>,
    #[dtype(is = index)]
    pub sizes_ty: Type<'a>,
    #[dtype(is = index)]
    pub strides_ty: Type<'a>,
    pub result: Type<'a>,
}


impl<'a> crate::ViewLikeOpInterface<'a> for ReinterpretCastOp<'a> {
    // the source is operand 0, the view result 0
    fn get_view_source<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> crate::ValueId {
        ssa.operand(op, 0)
    }

    fn get_view_dest<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> crate::ValueId {
        ssa.result(op, 0)
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept reinterpret_cast_accept_0 {
            input: r#"func.func @reinterpret_noop(%arg : memref<2x3x4xf32>) -> memref<2x3x4xf32> {
  %0 = memref.reinterpret_cast %arg to offset: [0], sizes: [2, 3, 4], strides: [12, 4, 1] : memref<2x3x4xf32> to memref<2x3x4xf32>
  return %0 : memref<2x3x4xf32>
}
"#,
            custom: r#"module {
  func.func @reinterpret_noop(%arg0: memref<2x3x4xf32>) -> memref<2x3x4xf32> {
    %reinterpret_cast = memref.reinterpret_cast %arg0 to offset: [0], sizes: [2, 3, 4], strides: [12, 4, 1] : memref<2x3x4xf32> to memref<2x3x4xf32>
    return %reinterpret_cast : memref<2x3x4xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<2x3x4xf32>) -> memref<2x3x4xf32>, sym_name = "reinterpret_noop"}> ({
  ^bb0(%arg0: memref<2x3x4xf32>):
    %0 = "memref.reinterpret_cast"(%arg0) <{operandSegmentSizes = array<i32: 1, 0, 0, 0>, static_offsets = array<i64: 0>, static_sizes = array<i64: 2, 3, 4>, static_strides = array<i64: 12, 4, 1>}> : (memref<2x3x4xf32>) -> memref<2x3x4xf32>
    "func.return"(%0) : (memref<2x3x4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept reinterpret_cast_accept_1 {
            input: r#"func.func @memref_reinterpret_cast_ranked_to_static_shape(%input : memref<2x3xf32>) {
  %output = memref.reinterpret_cast %input to
           offset: [0], sizes: [6, 1], strides: [1, 1]
           : memref<2x3xf32> to memref<6x1xf32>
  return
}
"#,
            custom: r#"module {
  func.func @memref_reinterpret_cast_ranked_to_static_shape(%arg0: memref<2x3xf32>) {
    %reinterpret_cast = memref.reinterpret_cast %arg0 to offset: [0], sizes: [6, 1], strides: [1, 1] : memref<2x3xf32> to memref<6x1xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<2x3xf32>) -> (), sym_name = "memref_reinterpret_cast_ranked_to_static_shape"}> ({
  ^bb0(%arg0: memref<2x3xf32>):
    %0 = "memref.reinterpret_cast"(%arg0) <{operandSegmentSizes = array<i32: 1, 0, 0, 0>, static_offsets = array<i64: 0>, static_sizes = array<i64: 6, 1>, static_strides = array<i64: 1, 1>}> : (memref<2x3xf32>) -> memref<6x1xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept reinterpret_cast_accept_2 {
            input: r#"func.func @reinterpret_of_cast(%arg : memref<?xi8>, %size: index) -> memref<?xi8> {
  %0 = memref.cast %arg : memref<?xi8> to memref<5xi8>
  %1 = memref.reinterpret_cast %0 to offset: [0], sizes: [%size], strides: [1] : memref<5xi8> to memref<?xi8>
  return %1 : memref<?xi8>
}
"#,
            custom: r#"module {
  func.func @reinterpret_of_cast(%arg0: memref<?xi8>, %arg1: index) -> memref<?xi8> {
    %cast = memref.cast %arg0 : memref<?xi8> to memref<5xi8>
    %reinterpret_cast = memref.reinterpret_cast %cast to offset: [0], sizes: [%arg1], strides: [1] : memref<5xi8> to memref<?xi8>
    return %reinterpret_cast : memref<?xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xi8>, index) -> memref<?xi8>, sym_name = "reinterpret_of_cast"}> ({
  ^bb0(%arg0: memref<?xi8>, %arg1: index):
    %0 = "memref.cast"(%arg0) : (memref<?xi8>) -> memref<5xi8>
    %1 = "memref.reinterpret_cast"(%0, %arg1) <{operandSegmentSizes = array<i32: 1, 0, 1, 0>, static_offsets = array<i64: 0>, static_sizes = array<i64: -9223372036854775808>, static_strides = array<i64: 1>}> : (memref<5xi8>, index) -> memref<?xi8>
    "func.return"(%1) : (memref<?xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify reinterpret_cast_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<2x3x4xf32>) -> memref<2x3x4xf32>, sym_name = "reinterpret_noop"}> ({
  ^bb0(%arg0: memref<2x3x4xf32>):
    %0 = "memref.reinterpret_cast"(%arg0, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 0, 0>, static_offsets = array<i64: 0>, static_sizes = array<i64: 2, 3, 4>, static_strides = array<i64: 12, 4, 1>}> : (memref<2x3x4xf32>, memref<2x3x4xf32>) -> memref<2x3x4xf32>
    "func.return"(%0) : (memref<2x3x4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'memref.reinterpret_cast' op operand #1 must be variadic of index, but got 'memref<2x3x4xf32>'"#,
        }
        reject_verify reinterpret_cast_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<2x3x4xf32>) -> memref<2x3x4xf32>, sym_name = "reinterpret_noop"}> ({
  ^bb0(%arg0: memref<2x3x4xf32>):
    %0 = "memref.reinterpret_cast"(%arg0, %arg0) <{operandSegmentSizes = array<i32: 1, 0, 0, 1>, static_offsets = array<i64: 0>, static_sizes = array<i64: 2, 3, 4>, static_strides = array<i64: 12, 4, 1>}> : (memref<2x3x4xf32>, memref<2x3x4xf32>) -> memref<2x3x4xf32>
    "func.return"(%0) : (memref<2x3x4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'memref.reinterpret_cast' op operand #1 must be variadic of index, but got 'memref<2x3x4xf32>'"#,
        }
    }
}

impl<'a> crate::OffsetSizeAndStrideOpInterface<'a> for ReinterpretCastOp<'a> {
    fn get_offset_size_and_stride_start_operand_index<O: crate::Registry<'a>>(&self, _: &mlircontext::SSA<'a, O>, _: mlircontext::OpId) -> u32 {
        1
    }

    fn get_array_attr_max_ranks<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> [u32; 3] {
        [ssa.value_type(ssa.results(op)[0]).dims().map_or(0, |d| d.len() as u32); 3]
    }

    fn get_offsets<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> Vec<ValueId> {
        ReinterpretCastOp::offsets(ssa, op).to_vec()
    }

    fn get_sizes<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> Vec<ValueId> {
        ReinterpretCastOp::sizes(ssa, op).to_vec()
    }

    fn get_strides<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> Vec<ValueId> {
        ReinterpretCastOp::strides(ssa, op).to_vec()
    }

    fn get_static_offsets<O: crate::Registry<'a>>(&self, _: &mlircontext::SSA<'a, O>, _: mlircontext::OpId) -> Vec<i64> {
        self.static_offsets.dense_values().unwrap_or_default()
    }

    fn get_static_sizes<O: crate::Registry<'a>>(&self, _: &mlircontext::SSA<'a, O>, _: mlircontext::OpId) -> Vec<i64> {
        self.static_sizes.dense_values().unwrap_or_default()
    }

    fn get_static_strides<O: crate::Registry<'a>>(&self, _: &mlircontext::SSA<'a, O>, _: mlircontext::OpId) -> Vec<i64> {
        self.static_strides.dense_values().unwrap_or_default()
    }
}
