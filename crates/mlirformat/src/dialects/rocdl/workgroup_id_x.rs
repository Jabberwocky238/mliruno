use super::*;

#[mlir::op(
    "rocdl.workgroup.id.x",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct BlockIdXOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
