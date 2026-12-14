use super::*;

/// stores a n-D block register region back to memory
#[mlir::op(
    "xegpu.store_nd",
    format = "$value `,` $TensorDesc `` index_list($offsets, $const_offsets) prop-dict attr-dict `:` type($value) `,` qualified(type($TensorDesc))",
    traits(StoreNd(value, tensor_desc, offsets, const_offsets, l1_hint, l2_hint, l3_hint, layout), WritesAny, DenseI64ArrayAttr(const_offsets))
)]
pub struct StoreNdOp {
    pub value: ValueId,
    #[name = "TensorDesc"]
    pub tensor_desc: ValueId,
    #[dtype(is = index)]
    pub offsets: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub const_offsets: Attribute<'static>,
    #[attr(dialect = "xegpu.cache_hint")]
    pub l1_hint: Option<Attribute<'static>>,
    #[attr(dialect = "xegpu.cache_hint")]
    pub l2_hint: Option<Attribute<'static>>,
    #[attr(dialect = "xegpu.cache_hint")]
    pub l3_hint: Option<Attribute<'static>>,
    pub layout: Option<Attribute<'static>>,
}
