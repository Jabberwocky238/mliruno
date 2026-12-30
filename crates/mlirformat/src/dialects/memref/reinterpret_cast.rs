use super::*;

use mlircontext::Attr;

#[mlir::op(
    "memref.reinterpret_cast",
    format = "$source `to` `offset` `` `:` index_list($offsets, $static_offsets) `` `,` `sizes` `` `:` index_list($sizes, $static_sizes) `` `,` `strides` `` `:` index_list($strides, $static_strides) attr-dict `:` type($source) `to` type($result)",
    traits(Pure, SingleOffsetSizeStride(result, offsets, sizes, strides, static_offsets, static_sizes, static_strides), ReinterpretCast(source, static_offsets, static_sizes, static_strides, result))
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
    pub static_offsets: Attr,
    #[attr(dense = "i64")]
    pub static_sizes: Attr,
    #[attr(dense = "i64")]
    pub static_strides: Attr,
    pub result: Ty,
}

impl ReinterpretCastOp {
    const NAMES: Option<crate::ResultNamesFn<Self>> = Some(|_, _| alloc::vec![Some("reinterpret_cast".into())]);
}
