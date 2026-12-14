use super::*;

#[mlir::op(
    "sparse_tensor.storage_specifier.set",
    format = "$specifier $specifierKind (`at` $level^)? `with` $value attr-dict `:` qualified(type($result))",
    traits(AnyTypeOf<SparseTensorStorageSpecifier>(specifier), Index(value), AnyTypeOf<SparseTensorStorageSpecifier>(result), AllTypesMatch(result, specifier), SpecifierAccess(specifier, specifier_kind, level))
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
