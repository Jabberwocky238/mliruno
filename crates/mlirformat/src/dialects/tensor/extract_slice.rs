use super::*;

#[mlir::op(
    "tensor.extract_slice",
    asm_name = "extracted_slice",
    format = "$source `` index_list($offsets, $static_offsets) index_list($sizes, $static_sizes) index_list($strides, $static_strides) attr-dict `:` type($source) `to` type($result)",
    traits(AlwaysSpeculatableImplTrait, AttrSizedOperandSegments, ConditionallySpeculatable, NoMemoryEffect, OffsetSizeStride(source, offsets, sizes, strides, static_offsets, static_sizes, static_strides), ExtractSlice(source, static_offsets, static_sizes, static_strides, result))
)]
pub struct ExtractSliceOp {
    pub source: ValueId,
    #[dtype(is = index)]
    pub offsets: Vec<ValueId>,
    #[dtype(is = index)]
    pub sizes: Vec<ValueId>,
    #[dtype(is = index)]
    pub strides: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub static_offsets: Attribute<'static>,
    #[attr(dense = "i64")]
    pub static_sizes: Attribute<'static>,
    #[attr(dense = "i64")]
    pub static_strides: Attribute<'static>,
    pub result: Type<'static>,
}
