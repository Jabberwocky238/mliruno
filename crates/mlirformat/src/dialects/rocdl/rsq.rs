use super::*;

#[mlir::op(
    "rocdl.rsq",
    format = "$arg qualified(type($arg)) attr-dict `->` qualified(type($res))",
    traits(Pure, LLVM_AnyFloat(arg), LLVM_AnyFloat(res))
)]
pub struct ROCDLRsqOp {
    pub arg: ValueId,
    pub res: Ty,
}
