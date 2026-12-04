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
#[mlir::op("memref.reinterpret_cast", asm_name = "reinterpret_cast", format = "$source `to` `offset` `` `:` custom<DynamicIndexList>($offsets, $static_offsets) `` `,` `sizes` `` `:` custom<DynamicIndexList>($sizes, $static_sizes) `` `,` `strides` `` `:` custom<DynamicIndexList>($strides, $static_strides) attr-dict `:` type($source) `to` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, AttrSizedOperandSegments, ConditionallySpeculatable, MemRefsNormalizable), effects(), ods("static_offsets" = C::DenseArray { elem: Elem::Int(64), order: None, min: None }, "static_sizes" = C::DenseArray { elem: Elem::Int(64), order: None, min: None }, "static_strides" = C::DenseArray { elem: Elem::Int(64), order: None, min: None }), kinds(results = [K::MemRef]))]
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
