use super::*;

/// prefetches a n-D block to cache
#[mlir::op(
    "xegpu.prefetch_nd",
    format = "$TensorDesc `` index_list($offsets, $const_offsets) prop-dict attr-dict `:` qualified(type($TensorDesc))",
    traits(PrefetchNd(tensor_desc, offsets, const_offsets, l1_hint, l2_hint, l3_hint, layout), DenseI64ArrayAttr(const_offsets))
)]
pub struct PrefetchNdOp {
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
