use super::*;

#[mlir::op(
    "rocdl.s.nop",
    format = "attr-dict $count",
    traits(CountI16(count))
)]
pub struct SNopOp {
    #[attr(int = "i16")]
    pub count: Attribute<'static>,
}
