use super::*;

#[mlir::op(
    "sparse_tensor.storage_specifier.set",
    format = "$specifier $specifierKind (`at` $level^)? `with` $value attr-dict `:` qualified(type($result))",
)]
pub struct SetStorageSpecifierOp {
    pub specifier: ValueId,
    #[name = "specifierKind"]
    pub specifier_kind: StorageSpecifierKind,
    #[attr(int = "index")]
    pub level: Option<Attribute<'static>>,
    #[dtype(is = index)]
    pub value: ValueId,
    pub result: Type<'static>,
}
