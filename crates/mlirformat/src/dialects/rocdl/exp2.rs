use super::*;

#[mlir::op(
    "rocdl.exp2",
    format = "$arg qualified(type($arg)) attr-dict `->` qualified(type($res))",
    traits(Pure, LLVM_AnyFloat(arg), LLVM_AnyFloat(res))
)]
pub struct ROCDLExp2Op {
    pub arg: ValueId,
    pub res: Ty,
}
