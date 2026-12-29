use super::*;

use mlircontext::Attr;

#[mlir::op(
    "linalg.index",
    format = "$dim attr-dict `:` type($result)",
    traits(Pure, ConfinedAttr<I64Attr, IntMinValue<0>>(dim), Index(result)),
    verify(LinalgIndex(dim))
)]
pub struct IndexOp {
    #[attr(int = "i64")]
    pub dim: Attr,
    #[dtype(is = index)]
    pub result: Ty,
}
