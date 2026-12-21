use super::*;

#[mlir::op(
    "llvm.and",
    format = "$lhs `,` $rhs attr-dict `:` type($res)",
    traits(Pure, SameOperandsAndResultType)
)]
pub struct AndOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub res: Ty,
}
