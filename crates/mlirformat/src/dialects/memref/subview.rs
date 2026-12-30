use super::*;

use mlircontext::Attr;

#[mlir::op(
    "memref.subview",
    format = "$source `` index_list($offsets, $static_offsets) index_list($sizes, $static_sizes) index_list($strides, $static_strides) attr-dict `:` type($source) `to` type($result)",
    traits(Pure, OffsetSizeStride(source, offsets, sizes, strides, static_offsets, static_sizes, static_strides), SubView(source, static_offsets, static_sizes, static_strides, result))
)]
pub struct SubViewOp {
    pub source: ValueId,
    #[dtype(is = index)]
    pub offsets: Vec<ValueId>,
    #[dtype(is = index)]
    pub sizes: Vec<ValueId>,
    #[dtype(is = index)]
    pub strides: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub static_offsets: Attr,
    #[attr(dense = "i64")]
    pub static_sizes: Attr,
    #[attr(dense = "i64")]
    pub static_strides: Attr,
    pub result: Ty,
}

impl SubViewOp {
    const NAMES: Option<crate::ResultNamesFn<Self>> = Some(|_, _| alloc::vec![Some("subview".into())]);
}
