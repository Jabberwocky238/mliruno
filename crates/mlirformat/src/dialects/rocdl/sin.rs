use super::*;

#[mlir::op(
    "rocdl.sin",
    format = "$arg qualified(type($arg)) attr-dict `->` qualified(type($res))",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct ROCDLSinOp {
    pub arg: ValueId,
    pub res: Type<'static>,
}
