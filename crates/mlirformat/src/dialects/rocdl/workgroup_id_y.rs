use super::*;

#[mlir::op(
    "rocdl.workgroup.id.y",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct BlockIdYOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
