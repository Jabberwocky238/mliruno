use super::*;

#[mlir::op(
    "arith.cmpi",
    format = "$predicate `,` $lhs `,` $rhs attr-dict `:` type($lhs)",
    traits(Pure, SameTypeOperands, Scalarizable, Tensorizable, Vectorizable, NonZeroSignlessIntegerOrIndexLike(lhs, rhs), BoolLike(result), ResultI1SameShape(lhs, result), Elementwise)
)]
pub struct CmpI {
    pub predicate: CmpIPredicate,
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[dtype(map(lhs, crate::Shaped::i1_like))]
    pub result: Ty,
}
