use super::*;

#[mlir::op(
    "memref.reinterpret_cast",
    asm_name = "reinterpret_cast",
    format = "$source `to` `offset` `` `:` index_list($offsets, $static_offsets) `` `,` `sizes` `` `:` index_list($sizes, $static_sizes) `` `,` `strides` `` `:` index_list($strides, $static_strides) attr-dict `:` type($source) `to` type($result)",
    traits(AlwaysSpeculatableImplTrait, AttrSizedOperandSegments, ConditionallySpeculatable, MemRefsNormalizable, NoMemoryEffect)
)]
pub struct ReinterpretCastOp {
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
