use super::*;

use mlircontext::Attr;

#[mlir::op(
    "tensor.collapse_shape",
    asm_name = "collapsed",
    format = "$src $reassociation attr-dict `:` type($src) `into` type($result)",
    traits(Pure, TensorCollapseShape(src, reassociation, result))
)]
pub struct CollapseShapeOp {
    pub src: ValueId,
    pub reassociation: Attr,
    pub result: Ty,
}
