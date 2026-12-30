use super::*;

use mlircontext::Attr;

#[mlir::op(
    "memref.expand_shape",
    format = "$src $reassociation `output_shape` index_list($output_shape, $static_output_shape) attr-dict `:` type($src) `into` type($result)",
    traits(Pure, MemrefExpandShape(src, output_shape, reassociation, static_output_shape, result))
)]
pub struct ExpandShapeOp {
    pub src: ValueId,
    #[dtype(is = index)]
    pub output_shape: Vec<ValueId>,
    pub reassociation: Attr,
    #[attr(dense = "i64")]
    pub static_output_shape: Attr,
    pub result: Ty,
}

impl ExpandShapeOp {
    const NAMES: Option<crate::ResultNamesFn<Self>> = Some(|_, _| alloc::vec![Some("expand_shape".into())]);
}
