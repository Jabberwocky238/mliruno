use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.cluster.ctaid.z",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct BlockInClusterIdZOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
