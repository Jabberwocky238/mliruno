use super::*;

#[mlir::op(
    "llvm.urem",
    format = "$lhs `,` $rhs attr-dict `:` type($res)",
    traits(Pure, SameOperandsAndResultType)
)]
pub struct URemOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub res: Ty,
}
