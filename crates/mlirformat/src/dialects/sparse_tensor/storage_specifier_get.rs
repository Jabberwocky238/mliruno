use super::*;

use mlircontext::Attr;

#[mlir::op(
    "sparse_tensor.storage_specifier.get",
    format = "$specifier $specifierKind (`at` $level^)? attr-dict `:` qualified(type($specifier))",
    traits(AnyTypeOf<SparseTensorStorageSpecifier>(specifier), Index(result), SpecifierAccess(specifier, specifier_kind, level))
)]
pub struct GetStorageSpecifierOp {
    pub specifier: ValueId,
    #[name = "specifierKind"]
    pub specifier_kind: StorageSpecifierKind,
    #[attr(int = "index")]
    pub level: Option<Attr>,
    #[dtype(is = index)]
    pub result: Ty,
}
