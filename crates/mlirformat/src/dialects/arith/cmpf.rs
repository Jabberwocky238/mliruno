use super::*;

use mlircontext::Attr;

#[mlir::op(
    "arith.cmpf",
    format = "$predicate `,` $lhs `,` $rhs (`fastmath` `` $fastmath^)? attr-dict `:` type($lhs)",
    traits(Pure, SameTypeOperands, Scalarizable, Tensorizable, Vectorizable, FloatLike(lhs, rhs), BoolLike(result), ResultI1SameShape(lhs, result), Elementwise)
)]
pub struct CmpF {
    pub predicate: CmpFPredicate,
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attr>,
    #[dtype(i1 = lhs)]
    pub result: Ty,
}
