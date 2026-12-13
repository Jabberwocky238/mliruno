use super::*;

#[mlir::op(
    "sparse_tensor.storage_specifier.get",
    format = "$specifier $specifierKind (`at` $level^)? attr-dict `:` qualified(type($specifier))",
)]
pub struct GetStorageSpecifierOp {
    pub specifier: ValueId,
    #[name = "specifierKind"]
    pub specifier_kind: StorageSpecifierKind,
    #[attr(int = "index")]
    pub level: Option<Attribute<'static>>,
    #[dtype(is = index)]
    pub result: Type<'static>,
}
