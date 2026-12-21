use super::*;

#[mlir::op(
    "llvm.lshr",
    format = "(`exact` $isExact^)? $lhs `,` $rhs attr-dict `:` type($res)",
    traits(Pure, SameOperandsAndResultType)
)]
pub struct LShrOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[name = "isExact"]
    pub is_exact: bool,
    pub res: Ty,
}
