use super::*;

use mlircontext::Attr;

#[mlir::op(
    "complex.powi",
    format = "$lhs `,` $rhs (`fastmath` `` $fastmath^)? attr-dict `:` type($result) `,` type($rhs)",
    traits(Pure, Elementwise, SameOperandsAndResultShape, AllTypesMatch(lhs, result))
)]
pub struct PowiOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[attr(dialect = "arith.fastmath")]
    pub fastmath: Option<Attr>,
    pub result: Ty,
}
