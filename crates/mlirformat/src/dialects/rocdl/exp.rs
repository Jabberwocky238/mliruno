use super::*;

#[mlir::op(
    "rocdl.exp",
    format = "$arg qualified(type($arg)) attr-dict `->` qualified(type($res))",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, LLVM_AnyFloat(arg), LLVM_AnyFloat(res))
)]
pub struct ROCDLExpOp {
    pub arg: ValueId,
    pub res: Type<'static>,
}
