use super::*;

use mlircontext::Attr;

#[mlir::op(
    "rocdl.s.sleep",
    format = "attr-dict $count",
    traits(I32Attr(count))
)]
pub struct SSleepOp {
    #[attr(int = "i32")]
    pub count: Attr,
}
