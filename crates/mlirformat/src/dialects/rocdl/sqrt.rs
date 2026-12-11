use super::*;

#[mlir::op(
    "rocdl.sqrt",
    format = "$arg qualified(type($arg)) attr-dict `->` qualified(type($res))",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct ROCDLSqrtOp {
    pub arg: ValueId,
    pub res: Type<'static>,
}
