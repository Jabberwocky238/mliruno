#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tensor.insert_slice`: insert_slice operation
///
/// The "insert_slice" operation insert a tensor `source` into another
/// tensor `dest` as specified by the operation's offsets, sizes and strides
/// arguments.
///
/// It returns a copy of `dest` with the proper slice updated with the value
/// of `source`.
///
/// The insert_slice operation supports the following arguments:
///
/// * source: the tensor that is inserted.
/// * dest: the tensor into which the source tensor is inserted.
/// * offsets: tensor-rank number of offsets into the `dest` tensor into which
///            the slice is inserted.
/// * sizes: tensor-rank number of sizes which specify the sizes of the source
///          tensor type.
/// * strides: tensor-rank number of strides that specify subsampling in each
///            dimension.
///
/// The representation based on offsets, sizes and strides support a
/// partially-static specification via attributes specified through the
/// `static_offsets`, `static_sizes` and `static_strides` arguments. A special
/// sentinel value ShapedType::kDynamic encodes that the corresponding entry has
/// a dynamic value.
///
/// After buffer allocation, the "insert_slice" op is expected to lower into a
/// memref.subview op.
///
/// An insert_slice operation may additionally specify insertion into a tensor
/// of higher rank than the source tensor, along dimensions that are statically
/// known to be of size 1.
/// This rank-altering behavior is not required by the op semantics: this
/// flexibility allows to progressively drop unit dimensions while lowering
/// between different flavors of ops on that operate on tensors.
/// The rank-altering behavior of tensor.insert_slice matches the rank-reducing
/// behavior of tensor.extract_slice.
///
/// #### Verification in the rank-reduced case
///
/// The same verification discussion and mechanisms apply as for ExtractSliceOp.
/// Unlike ExtractSliceOp however, there is no need for a specific inference.
///
/// Example:
///
/// ```mlir
/// // Rank-altering insert_slice.
/// %1 = tensor.insert_slice %t into %0[0, 0, 0][1, 16, 4][1, 1, 1] :
///   tensor<16x4xf32> into tensor<8x16x4xf32>
/// %3 = tensor.insert_slice %tt into %2[%o0, 4, %o2][1, %sz1, 1][1, %st1, 1] :
///   tensor<1x?xf32> into tensor<8x16x4xf32>
/// ```
#[mlir::op("tensor.insert_slice", asm_name = "inserted_slice", format = "$source `into` $dest `` custom<DynamicIndexList>($offsets, $static_offsets) custom<DynamicIndexList>($sizes, $static_sizes) custom<DynamicIndexList>($strides, $static_strides) attr-dict `:` type($source) `into` type($dest)", results(result), traits(AlwaysSpeculatableImplTrait, AttrSizedOperandSegments, ConditionallySpeculatable), effects(), ods("static_offsets" = C::DenseArray { elem: Elem::Int(64), order: None, min: None }, "static_sizes" = C::DenseArray { elem: Elem::Int(64), order: None, min: None }, "static_strides" = C::DenseArray { elem: Elem::Int(64), order: None, min: None }), kinds(results = [K::Tensor]))]
pub struct InsertSliceOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(result)]
    pub dest: ValueId,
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
