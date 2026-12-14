use super::*;

#[mlir::op(
    "sparse_tensor.storage_specifier.init",
    format = "attr-dict (`with` $source^)? `:` (`from` qualified(type($source))^ `to`)? qualified(type($result))",
    traits(AnyTypeOf<SparseTensorStorageSpecifier>(source, result))
)]
pub struct StorageSpecifierInitOp {
    pub source: Option<ValueId>,
    pub result: Type<'static>,
}
