use super::*;

#[mlir::op(
    "rocdl.log",
    format = "$arg qualified(type($arg)) attr-dict `->` qualified(type($res))",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct ROCDLLogOp {
    pub arg: ValueId,
    pub res: Type<'static>,
}
