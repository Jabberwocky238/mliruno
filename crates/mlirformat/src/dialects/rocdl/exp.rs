use super::*;

#[mlir::op(
    "rocdl.exp",
    format = "$arg qualified(type($arg)) attr-dict `->` qualified(type($res))",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct ROCDLExpOp {
    pub arg: ValueId,
    pub res: Type<'static>,
}
