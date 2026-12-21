use super::*;

#[mlir::op(
    "index.mul",
    format = "$lhs `,` $rhs attr-dict",
    traits(Pure, IsCommutative, AllTypesMatch(lhs, rhs))
)]
pub struct MulOp {
    #[dtype(is = index)]
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[dtype(is = index)]
    pub result: Ty,
}
