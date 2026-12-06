use super::*;

#[mlir::op(
    "tensor.insert_slice",
    asm_name = "inserted_slice",
    format = "$source `into` $dest `` index_list($offsets, $static_offsets) index_list($sizes, $static_sizes) index_list($strides, $static_strides) attr-dict `:` type($source) `into` type($dest)",
    results(result),
    traits(AlwaysSpeculatableImplTrait, AttrSizedOperandSegments, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct InsertSliceOp {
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
