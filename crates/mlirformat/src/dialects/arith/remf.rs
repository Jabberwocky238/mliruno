use super::*;

use mlircontext::Attr;

#[mlir::op(
    "arith.remf",
    format = "$lhs `,` $rhs (`fastmath` `` $fastmath^)? attr-dict `:` type($result)",
    traits(Pure, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable, FloatLike(lhs, rhs, result), Elementwise)
)]
pub struct RemF {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[name = "fastmath"]
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attr>,
    pub result: Ty,
}
