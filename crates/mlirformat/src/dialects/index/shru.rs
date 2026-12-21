use super::*;

#[mlir::op(
    "index.shru",
    format = "$lhs `,` $rhs attr-dict",
    traits(Pure, AllTypesMatch(lhs, rhs))
)]
pub struct ShrUOp {
    #[dtype(is = index)]
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[dtype(is = index)]
    pub result: Ty,
}
