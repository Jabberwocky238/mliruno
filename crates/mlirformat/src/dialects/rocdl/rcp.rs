use super::*;

#[mlir::op(
    "rocdl.rcp",
    format = "$arg qualified(type($arg)) attr-dict `->` qualified(type($res))",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct ROCDLRcpOp {
    pub arg: ValueId,
    pub res: Type<'static>,
}
