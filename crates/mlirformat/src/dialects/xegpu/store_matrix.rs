use super::*;

#[mlir::op(
    "xegpu.store_matrix",
    format = "$data `,` $mem_desc `` index_list($offsets, $const_offsets) prop-dict attr-dict `` `:` type(operands)",
    traits(StoreMatrixElem(data, mem_desc), StoreMatrix(data, mem_desc, subgroup_block_io, layout), WritesAny, DenseI64ArrayAttr(const_offsets))
)]
pub struct StoreMatrixOp {
    pub data: ValueId,
    pub mem_desc: ValueId,
    pub offsets: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub const_offsets: Attribute<'static>,
    pub subgroup_block_io: bool,
    pub layout: Option<Attribute<'static>>,
}
