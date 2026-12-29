use super::*;

use mlircontext::Attr;

#[mlir::op(
    "rocdl.s.nop",
    format = "attr-dict $count",
    traits(I16Attr(count))
)]
pub struct SNopOp {
    #[attr(int = "i16")]
    pub count: Attr,
}
