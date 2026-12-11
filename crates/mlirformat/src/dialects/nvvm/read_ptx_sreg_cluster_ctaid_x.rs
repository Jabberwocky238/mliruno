use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.cluster.ctaid.x",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct BlockInClusterIdXOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
