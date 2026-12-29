use super::*;

use mlircontext::Attr;

#[mlir::op(
    "rocdl.iglp.opt",
    format = "$variant attr-dict",
    traits(I32Attr(variant))
)]
pub struct IglpOptOp {
    #[attr(int = "i32")]
    pub variant: Attr,
}
