use super::*;

#[mlir::op(
    "tensor.insert_slice",
    asm_name = "inserted_slice",
    format = "$source `into` $dest `` index_list($offsets, $static_offsets) index_list($sizes, $static_sizes) index_list($strides, $static_strides) attr-dict `:` type($source) `into` type($dest)",
    traits(AlwaysSpeculatableImplTrait, AttrSizedOperandSegments, ConditionallySpeculatable, NoMemoryEffect, AllTypesMatch(dest, result), OffsetSizeStride(result, offsets, sizes, strides, static_offsets, static_sizes, static_strides), InsertSlice(source, dest, static_offsets, static_sizes, static_strides))
)]
pub struct InsertSliceOp {
    pub source: ValueId,
    pub dest: ValueId,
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
