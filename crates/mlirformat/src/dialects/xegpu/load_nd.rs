use super::*;

use mlircontext::Attr;

/// loads a n-D block from memory (represented by TensorDesc)to registers (represented by vector)
#[mlir::op(
    "xegpu.load_nd",
    format = "$TensorDesc `` index_list($offsets, $const_offsets) prop-dict attr-dict `:` qualified(type($TensorDesc)) `->` type($value)",
    traits(LoadNd(tensor_desc, offsets, const_offsets, packed, transpose, l1_hint, l2_hint, l3_hint, layout, value), ReadsAny, DenseI64ArrayAttr(const_offsets), DenseI64ArrayAttr(transpose))
)]
pub struct LoadNdOp {
    #[name = "TensorDesc"]
    pub tensor_desc: ValueId,
    #[dtype(is = index)]
    pub offsets: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub const_offsets: Attr,
    pub packed: bool,
    #[attr(dense = "i64")]
    pub transpose: Option<Attr>,
    #[attr(dialect = "xegpu.cache_hint")]
    pub l1_hint: Option<Attr>,
    #[attr(dialect = "xegpu.cache_hint")]
    pub l2_hint: Option<Attr>,
    #[attr(dialect = "xegpu.cache_hint")]
    pub l3_hint: Option<Attr>,
    pub layout: Option<Attr>,
    pub value: Ty,
}
