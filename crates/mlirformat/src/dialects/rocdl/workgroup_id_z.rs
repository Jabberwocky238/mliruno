use super::*;

#[mlir::op(
    "rocdl.workgroup.id.z",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct BlockIdZOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
