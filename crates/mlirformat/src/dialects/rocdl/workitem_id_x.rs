use super::*;

#[mlir::op(
    "rocdl.workitem.id.x",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct ThreadIdXOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
