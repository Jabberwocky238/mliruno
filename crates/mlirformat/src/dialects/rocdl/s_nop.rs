use super::*;

#[mlir::op(
    "rocdl.s.nop",
    format = "attr-dict $count"
)]
pub struct SNopOp {
    #[attr(int = "i16")]
    pub count: Attribute<'static>,
}
