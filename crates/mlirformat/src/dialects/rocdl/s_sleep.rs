use super::*;

#[mlir::op(
    "rocdl.s.sleep",
    format = "attr-dict $count"
)]
pub struct SSleepOp {
    #[attr(int = "i32")]
    pub count: Attribute<'static>,
}
