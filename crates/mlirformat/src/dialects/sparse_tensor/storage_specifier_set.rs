#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Set the field of the storage specifier to the given input value. Returns
/// the updated storage_specifier as a new SSA value.
///
/// Example of updating the sizes of the coordinates array for level 0:
///
/// ```mlir
/// %0 = sparse_tensor.storage_specifier.set %arg0 crd_mem_sz at 0 with %new_sz
///    : !sparse_tensor.storage_specifier<#COO>
/// ```
#[mlir::op("sparse_tensor.storage_specifier.set", format = "$specifier $specifierKind (`at` $level^)? `with` $value attr-dict `:` qualified(type($result))", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("specifierKind" = C::DialectCases("sparse_tensor.kind", Pick::OneOf(&["lvl_sz", "pos_mem_sz", "crd_mem_sz", "val_mem_sz", "dim_offset", "dim_stride"]))), kinds(operands = [K::Any, K::Index]))]
pub struct SetStorageSpecifierOp<'a> {
    #[slot(result)]
    pub specifier: ValueId,
    #[slot(value_ty)]
    pub value: ValueId,
    #[attr(name = "specifierKind", dialect = "sparse_tensor<kind")]
    pub specifier_kind: Attribute<'a>,
    #[attr(int = "index")]
    pub level: Option<Attribute<'a>>,
    #[dtype(is = index)]
    pub value_ty: Type<'a>,
    #[dtype(strip = "sparse_tensor.storage_specifier")]
    pub result: Type<'a>,
}
