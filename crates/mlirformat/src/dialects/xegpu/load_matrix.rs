use super::*;

#[mlir::op(
    "xegpu.load_matrix",
    format = "$mem_desc `` index_list($offsets, $const_offsets) prop-dict attr-dict `` `:` type(operands) `->` type(results)",
    traits(LoadMatrixElem(mem_desc, res), LoadMatrix(mem_desc, subgroup_block_io, layout, res), ReadsAny, DenseI64ArrayAttr(const_offsets))
)]
pub struct LoadMatrixOp {
    pub mem_desc: ValueId,
    pub offsets: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub const_offsets: Attribute<'static>,
    pub subgroup_block_io: bool,
    pub layout: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
