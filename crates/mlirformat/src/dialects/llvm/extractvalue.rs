use super::*;

#[mlir::op(
    "llvm.extractvalue",
    generic_only,
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct ExtractValueOp {
    pub container: ValueId,
    #[attr(dense = "i64")]
    pub position: Attribute<'static>,
    pub res: Type<'static>,
}
