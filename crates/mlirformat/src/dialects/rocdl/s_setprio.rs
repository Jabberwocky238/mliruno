use super::*;

#[mlir::op(
    "rocdl.s.setprio",
    format = "$priority attr-dict"
)]
pub struct SetPrioOp {
    #[attr(int = "i16")]
    pub priority: Attribute<'static>,
}
