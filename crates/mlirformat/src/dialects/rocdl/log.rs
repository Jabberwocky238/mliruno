use super::*;

#[mlir::op(
    "rocdl.log",
    format = "$arg qualified(type($arg)) attr-dict `->` qualified(type($res))",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, LLVM_AnyFloat(arg), LLVM_AnyFloat(res))
)]
pub struct ROCDLLogOp {
    pub arg: ValueId,
    pub res: Type<'static>,
}
