use super::*;

#[mlir::op(
    "memref.reinterpret_cast",
    asm_name = "reinterpret_cast",
    format = "$source `to` `offset` `` `:` index_list($offsets, $static_offsets) `` `,` `sizes` `` `:` index_list($sizes, $static_sizes) `` `,` `strides` `` `:` index_list($strides, $static_strides) attr-dict `:` type($source) `to` type($result)",
    results(result),
    traits(AlwaysSpeculatableImplTrait, AttrSizedOperandSegments, ConditionallySpeculatable, MemRefsNormalizable)
)]
pub struct ReinterpretCastOp {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(offsets_ty)]
    pub offsets: Vec<ValueId>,
    #[slot(sizes_ty)]
    pub sizes: Vec<ValueId>,
    #[slot(strides_ty)]
    pub strides: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub static_offsets: Attribute<'static>,
    #[attr(dense = "i64")]
    pub static_sizes: Attribute<'static>,
    #[attr(dense = "i64")]
    pub static_strides: Attribute<'static>,
    pub source_ty: Type<'static>,
    #[dtype(is = index)]
    pub offsets_ty: Type<'static>,
    #[dtype(is = index)]
    pub sizes_ty: Type<'static>,
    #[dtype(is = index)]
    pub strides_ty: Type<'static>,
    pub result: Type<'static>,
}
