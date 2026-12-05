#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `memref.subview`: memref subview operation
///
/// The `subview` operation converts a memref type to a memref type which
/// represents a reduced-size view of the original memref as specified by the
/// operation's offsets, sizes and strides arguments.
///
/// The `subview` operation supports the following arguments:
///
/// * source: the "base" memref on which to create a "view" memref.
/// * offsets: memref-rank number of offsets into the "base" memref at which to
///            create the "view" memref.
/// * sizes: memref-rank number of sizes which specify the sizes of the result
///          "view" memref type.
/// * strides: memref-rank number of strides that compose multiplicatively with
///            the base memref strides in each dimension.
///
/// The representation based on offsets, sizes and strides support a
/// partially-static specification via attributes specified through the
/// `static_offsets`, `static_sizes` and `static_strides` arguments. A special
/// sentinel value `ShapedType::kDynamic` encodes that the corresponding entry
/// has a dynamic value.
///
/// A `subview` operation may additionally reduce the rank of the resulting
/// view by removing dimensions that are statically known to be of size 1.
///
/// In the absence of rank reductions, the resulting memref type is computed
/// as follows:
/// ```text
/// result_sizes[i] = size_operands[i]
/// result_strides[i] = src_strides[i] * stride_operands[i]
/// result_offset = src_offset + dot_product(offset_operands, src_strides)
/// ```
///
/// The offset, size and stride operands must be in-bounds with respect to the
/// source memref. When possible, the static operation verifier will detect
/// out-of-bounds subviews. Subviews that cannot be confirmed to be in-bounds
/// or out-of-bounds based on compile-time information are valid. However,
/// performing an out-of-bounds subview at runtime is undefined behavior.
///
/// Example 1:
///
/// Consecutive `subview` operations on memref's with static dimensions.
///
/// We distinguish between *underlying memory* — the sequence of elements as
/// they appear in the contiguous memory of the memref — and the
/// *strided memref*, which refers to the underlying memory interpreted
/// according to specified offsets, sizes, and strides.
///
/// ```mlir
/// %result1 = memref.subview %arg0[1, 1][4, 4][2, 2]
/// : memref<8x8xf32, strided<[8, 1], offset: 0>> to
///   memref<4x4xf32, strided<[16, 2], offset: 9>>
///
/// %result2 = memref.subview %result1[1, 1][2, 2][2, 2]
/// : memref<4x4xf32, strided<[16, 2], offset: 9>> to
///   memref<2x2xf32, strided<[32, 4], offset: 27>>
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
/// Following the first `subview`, the strided memref elements of `%result1`
/// are:
///
/// ```mlir
/// [[10, 12, 14, 16],
/// [26, 28, 30, 32],
/// [42, 44, 46, 48],
/// [58, 60, 62, 64]]
/// ```
///
/// Note: The offset and strides are relative to the strided memref of `%arg0`
/// (compare to the corresponding `reinterpret_cast` example).
///
/// The second `subview` results in the following strided memref for
/// `%result2`:
///
/// ```mlir
/// [[28, 32],
/// [60, 64]]
/// ```
///
/// Unlike the `reinterpret_cast`, the values are relative to the strided
/// memref of the input (`%result1` in this case) and not its
/// underlying memory.
///
/// Example 2:
///
/// ```mlir
/// // Subview of static memref with strided layout at static offsets, sizes
/// // and strides.
/// %1 = memref.subview %0[4, 2][8, 2][3, 2]
///     : memref<64x4xf32, strided<[7, 9], offset: 91>> to
///       memref<8x2xf32, strided<[21, 18], offset: 137>>
/// ```
///
/// Example 3:
///
/// ```mlir
/// // Subview of static memref with identity layout at dynamic offsets, sizes
/// // and strides.
/// %1 = memref.subview %0[%off0, %off1][%sz0, %sz1][%str0, %str1]
///     : memref<64x4xf32> to memref<?x?xf32, strided<[?, ?], offset: ?>>
/// ```
///
/// Example 4:
///
/// ```mlir
/// // Subview of dynamic memref with strided layout at dynamic offsets and
/// // strides, but static sizes.
/// %1 = memref.subview %0[%off0, %off1][4, 4][%str0, %str1]
///     : memref<?x?xf32, strided<[?, ?], offset: ?>> to
///       memref<4x4xf32, strided<[?, ?], offset: ?>>
/// ```
///
/// Example 5:
///
/// ```mlir
/// // Rank-reducing subviews.
/// %1 = memref.subview %0[0, 0, 0][1, 16, 4][1, 1, 1]
///     : memref<8x16x4xf32> to memref<16x4xf32>
/// %3 = memref.subview %2[3, 4, 2][1, 6, 3][1, 1, 1]
///     : memref<8x16x4xf32> to memref<6x3xf32, strided<[4, 1], offset: 210>>
/// ```
///
/// Example 6:
///
/// ```mlir
/// // Identity subview. The subview is the full source memref.
/// %1 = memref.subview %0[0, 0, 0] [8, 16, 4] [1, 1, 1]
///     : memref<8x16x4xf32> to memref<8x16x4xf32>
/// ```
#[mlir::op(
    "memref.subview",
    asm_name = "subview",
    format = "$source `` custom<DynamicIndexList>($offsets, $static_offsets) custom<DynamicIndexList>($sizes, $static_sizes) custom<DynamicIndexList>($strides, $static_strides) attr-dict `:` type($source) `to` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        AttrSizedOperandSegments,
        ConditionallySpeculatable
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
            Tp::MemRef,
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
pub struct SubViewOp<'a> {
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


impl<'a> crate::ViewLikeOpInterface<'a> for SubViewOp<'a> {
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
        accept subview_accept_0 {
            input: r#"func.func @subview_scalar_fold(%arg0: memref<f32>) -> memref<f32> {
  %c = memref.subview %arg0[] [] [] : memref<f32> to memref<f32>
  return %c : memref<f32>
}
"#,
            custom: r#"module {
  func.func @subview_scalar_fold(%arg0: memref<f32>) -> memref<f32> {
    %subview = memref.subview %arg0[] [] [] : memref<f32> to memref<f32>
    return %subview : memref<f32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>) -> memref<f32>, sym_name = "subview_scalar_fold"}> ({
  ^bb0(%arg0: memref<f32>):
    %0 = "memref.subview"(%arg0) <{operandSegmentSizes = array<i32: 1, 0, 0, 0>, static_offsets = array<i64>, static_sizes = array<i64>, static_strides = array<i64>}> : (memref<f32>) -> memref<f32>
    "func.return"(%0) : (memref<f32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept subview_accept_1 {
            input: r#"func.func @subview(%memref: memref<1xf32>, %offset: index) {
  memref.subview %memref[%offset] [1] [1] : 
      memref<1xf32> to 
      memref<1xf32, strided<[1], offset: ?>>
  return
}
"#,
            custom: r#"module {
  func.func @subview(%arg0: memref<1xf32>, %arg1: index) {
    %subview = memref.subview %arg0[%arg1] [1] [1] : memref<1xf32> to memref<1xf32, strided<[1], offset: ?>>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<1xf32>, index) -> (), sym_name = "subview"}> ({
  ^bb0(%arg0: memref<1xf32>, %arg1: index):
    %0 = "memref.subview"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1, 0, 0>, static_offsets = array<i64: -9223372036854775808>, static_sizes = array<i64: 1>, static_strides = array<i64: 1>}> : (memref<1xf32>, index) -> memref<1xf32, strided<[1], offset: ?>>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept subview_accept_2 {
            input: r#"func.func @extract_aligned_pointer_as_index(%arg0: memref<f32>) -> index {
  %c = memref.subview %arg0[] [] [] : memref<f32> to memref<f32>
  %r = memref.extract_aligned_pointer_as_index %arg0: memref<f32> -> index
  return %r : index
}
"#,
            custom: r#"module {
  func.func @extract_aligned_pointer_as_index(%arg0: memref<f32>) -> index {
    %subview = memref.subview %arg0[] [] [] : memref<f32> to memref<f32>
    %intptr = memref.extract_aligned_pointer_as_index %arg0 : memref<f32> -> index
    return %intptr : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>) -> index, sym_name = "extract_aligned_pointer_as_index"}> ({
  ^bb0(%arg0: memref<f32>):
    %0 = "memref.subview"(%arg0) <{operandSegmentSizes = array<i32: 1, 0, 0, 0>, static_offsets = array<i64>, static_sizes = array<i64>, static_strides = array<i64>}> : (memref<f32>) -> memref<f32>
    %1 = "memref.extract_aligned_pointer_as_index"(%arg0) : (memref<f32>) -> index
    "func.return"(%1) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept subview_cover_0 {
            input: r#"func.func @subview_dynamic(%memref: memref<?x4xf32>, %offset: index, %size: index, %stride: index) {
    memref.subview %memref[%offset, 0] [%size, 4] [%stride, 1] : 
        memref<?x4xf32> to 
        memref<?x4xf32, strided<[?, 1], offset: ?>>
    return
}
"#,
            custom: r#"module {
  func.func @subview_dynamic(%arg0: memref<?x4xf32>, %arg1: index, %arg2: index, %arg3: index) {
    %subview = memref.subview %arg0[%arg1, 0] [%arg2, 4] [%arg3, 1] : memref<?x4xf32> to memref<?x4xf32, strided<[?, 1], offset: ?>>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?x4xf32>, index, index, index) -> (), sym_name = "subview_dynamic"}> ({
  ^bb0(%arg0: memref<?x4xf32>, %arg1: index, %arg2: index, %arg3: index):
    %0 = "memref.subview"(%arg0, %arg1, %arg2, %arg3) <{operandSegmentSizes = array<i32: 1, 1, 1, 1>, static_offsets = array<i64: -9223372036854775808, 0>, static_sizes = array<i64: -9223372036854775808, 4>, static_strides = array<i64: -9223372036854775808, 1>}> : (memref<?x4xf32>, index, index, index) -> memref<?x4xf32, strided<[?, 1], offset: ?>>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

impl<'a> crate::OffsetSizeAndStrideOpInterface<'a> for SubViewOp<'a> {
    fn get_offset_size_and_stride_start_operand_index<O: crate::Registry<'a>>(&self, _: &mlircontext::SSA<'a, O>, _: mlircontext::OpId) -> u32 {
        1
    }

    fn get_array_attr_max_ranks<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> [u32; 3] {
        [ssa.value_type(ssa.operands(op)[0]).dims().map_or(0, |d| d.len() as u32); 3]
    }

    fn get_offsets<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> Vec<ValueId> {
        SubViewOp::offsets(ssa, op).to_vec()
    }

    fn get_sizes<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> Vec<ValueId> {
        SubViewOp::sizes(ssa, op).to_vec()
    }

    fn get_strides<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> Vec<ValueId> {
        SubViewOp::strides(ssa, op).to_vec()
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
