use super::*;

use mlircontext::Attr;

#[mlir::op(
    "llvm.mlir.metadata_as_value",
    format = "$metadata attr-dict",
    traits(Pure, ConstantLike, AnyTypeOf<LLVM_MetadataType>(res))
)]
pub struct MetadataAsValueOp {
    pub metadata: Attr,
    #[dtype(is = "!llvm.metadata")]
    pub res: Ty,
}
