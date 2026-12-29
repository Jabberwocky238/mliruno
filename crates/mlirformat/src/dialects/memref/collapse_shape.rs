use super::*;

use mlircontext::Attr;

#[mlir::op(
    "memref.collapse_shape",
    asm_name = "collapse_shape",
    format = "$src $reassociation attr-dict `:` type($src) `into` type($result)",
    traits(Pure, MemrefCollapseShape(src, reassociation, result))
)]
pub struct CollapseShapeOp {
    pub src: ValueId,
    pub reassociation: Attr,
    pub result: Ty,
}
