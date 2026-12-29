use super::*;

use mlircontext::Attr;

#[mlir::op(
    "rocdl.s.setprio",
    format = "$priority attr-dict",
    traits(I16Attr(priority))
)]
pub struct SetPrioOp {
    #[attr(int = "i16")]
    pub priority: Attr,
}
