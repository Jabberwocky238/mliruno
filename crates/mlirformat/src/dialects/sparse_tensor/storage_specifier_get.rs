#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Returns the requested field of the given storage_specifier.
///
/// Example of querying the size of the coordinates array for level 0:
///
/// ```mlir
/// %0 = sparse_tensor.storage_specifier.get %arg0 crd_mem_sz at 0
///      : !sparse_tensor.storage_specifier<#COO>
/// ```
#[mlir::op("sparse_tensor.storage_specifier.get", format = "$specifier $specifierKind (`at` $level^)? attr-dict`:` qualified(type($specifier))", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("specifierKind" = C::DialectCases("sparse_tensor.kind", Pick::OneOf(&["lvl_sz", "pos_mem_sz", "crd_mem_sz", "val_mem_sz", "dim_offset", "dim_stride"]))), kinds(results = [K::Index]))]
pub struct GetStorageSpecifierOp<'a> {
    #[slot(specifier_ty)]
    pub specifier: ValueId,
    #[attr(name = "specifierKind", dialect = "sparse_tensor<kind")]
    pub specifier_kind: Attribute<'a>,
    #[attr(int = "index")]
    pub level: Option<Attribute<'a>>,
    #[dtype(strip = "sparse_tensor.storage_specifier")]
    pub specifier_ty: Type<'a>,
    #[dtype(is = index)]
    pub result: Type<'a>,
}
