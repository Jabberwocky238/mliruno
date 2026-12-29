use super::*;

use mlircontext::Attr;

#[mlir::op(
    "arith.maximumf",
    format = "$lhs `,` $rhs (`fastmath` `` $fastmath^)? attr-dict `:` type($result)",
    traits(Pure, IsCommutative, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable, FloatLike(lhs, rhs, result), Elementwise)
)]
pub struct MaximumF {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[name = "fastmath"]
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attr>,
    pub result: Ty,
}
