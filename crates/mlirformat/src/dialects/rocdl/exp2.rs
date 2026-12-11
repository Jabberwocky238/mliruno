use super::*;

#[mlir::op(
    "rocdl.exp2",
    format = "$arg qualified(type($arg)) attr-dict `->` qualified(type($res))",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct ROCDLExp2Op {
    pub arg: ValueId,
    pub res: Type<'static>,
}
