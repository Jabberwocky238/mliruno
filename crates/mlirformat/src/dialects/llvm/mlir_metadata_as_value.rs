use super::*;

#[mlir::op(
    "llvm.mlir.metadata_as_value",
    format = "$metadata attr-dict",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike)
)]
pub struct MetadataAsValueOp {
    pub metadata: Attribute<'static>,
    #[dtype(is = "!llvm.metadata")]
    pub res: Type<'static>,
}
