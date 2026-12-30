use super::*;

#[mlir::op(
    "arith.cmpf",
    format = "$predicate `,` $lhs `,` $rhs (`fastmath` `` $fastmath^)? attr-dict `:` type($lhs)",
    traits(Pure, SameTypeOperands, Scalarizable, Tensorizable, Vectorizable, FloatLike(lhs, rhs), BoolLike(result), ResultI1SameShape(lhs, result), Elementwise)
)]
pub struct CmpF {
    pub predicate: CmpFPredicate,
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[attr(default = "none")]
    pub fastmath: Option<FastMathFlags>,
    #[dtype(map(lhs, crate::Shaped::i1_like))]
    pub result: Ty,
}
