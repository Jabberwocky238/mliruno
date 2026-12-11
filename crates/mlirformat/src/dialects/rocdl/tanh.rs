use super::*;

#[mlir::op(
    "rocdl.tanh",
    format = "$arg qualified(type($arg)) attr-dict `->` qualified(type($res))",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct ROCDLTanhOp {
    pub arg: ValueId,
    pub res: Type<'static>,
}
