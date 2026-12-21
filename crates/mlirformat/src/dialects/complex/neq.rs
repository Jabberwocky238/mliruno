use super::*;

#[mlir::op(
    "complex.neq",
    format = "$lhs `,` $rhs attr-dict `:` type($lhs)",
    traits(Pure, Elementwise, AllTypesMatch(lhs, rhs))
)]
pub struct NotEqualOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[dtype(is = i1)]
    pub result: Ty,
}
