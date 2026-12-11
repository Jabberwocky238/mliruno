use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.cluster.ctaid.y",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct BlockInClusterIdYOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
