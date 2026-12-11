use super::*;

#[mlir::op(
    "rocdl.cos",
    format = "$arg qualified(type($arg)) attr-dict `->` qualified(type($res))",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct ROCDLCosOp {
    pub arg: ValueId,
    pub res: Type<'static>,
}
