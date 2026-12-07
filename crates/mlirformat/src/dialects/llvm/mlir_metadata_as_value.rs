use super::*;

#[mlir::op(
    "llvm.mlir.metadata_as_value",
    format = "$metadata attr-dict",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike, NoMemoryEffect)
)]
pub struct MetadataAsValueOp {
    pub metadata: Attribute<'static>,
    #[dtype(is = "!llvm.metadata")]
    pub res: Type<'static>,
}
