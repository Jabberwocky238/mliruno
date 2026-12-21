use super::*;

#[mlir::op(
    "llvm.freeze",
    format = "$val attr-dict `:` type($val)",
    traits(Pure, SameOperandsAndResultType)
)]
pub struct FreezeOp {
    pub val: ValueId,
    pub res: Ty,
}
