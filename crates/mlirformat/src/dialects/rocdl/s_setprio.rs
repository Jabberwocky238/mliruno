use super::*;

#[mlir::op(
    "rocdl.s.setprio",
    format = "$priority attr-dict",
    traits(Setprio(priority))
)]
pub struct SetPrioOp {
    #[attr(int = "i16")]
    pub priority: Attribute<'static>,
}
