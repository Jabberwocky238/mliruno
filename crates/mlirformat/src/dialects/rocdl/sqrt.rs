use super::*;

#[mlir::op(
    "rocdl.sqrt",
    format = "$arg qualified(type($arg)) attr-dict `->` qualified(type($res))",
    traits(Pure, LLVM_AnyFloat(arg), LLVM_AnyFloat(res))
)]
pub struct ROCDLSqrtOp {
    pub arg: ValueId,
    pub res: Ty,
}
