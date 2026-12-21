use super::*;

#[mlir::op(
    "index.xor",
    format = "$lhs `,` $rhs attr-dict",
    traits(Pure, IsCommutative, AllTypesMatch(lhs, rhs))
)]
pub struct XOrOp {
    #[dtype(is = index)]
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[dtype(is = index)]
    pub result: Ty,
}
