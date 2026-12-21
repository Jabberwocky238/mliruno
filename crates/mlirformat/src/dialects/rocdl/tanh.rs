use super::*;

#[mlir::op(
    "rocdl.tanh",
    format = "$arg qualified(type($arg)) attr-dict `->` qualified(type($res))",
    traits(Pure, LLVM_AnyFloat(arg), LLVM_AnyFloat(res))
)]
pub struct ROCDLTanhOp {
    pub arg: ValueId,
    pub res: Ty,
}
