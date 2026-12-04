#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.declare`: declare implicit region
///
/// The "acc.declare" operation represents an implicit declare region in
/// function (and subroutine in Fortran).
///
/// Example:
///
/// ```mlir
/// %pa = acc.present varPtr(%a : memref<10x10xf32>) -> memref<10x10xf32>
/// acc.declare dataOperands(%pa: memref<10x10xf32>) {
///   // implicit region
/// }
/// ```
#[mlir::op("acc.declare", format = "`dataOperands` `(` $dataClauseOperands `:` type($dataClauseOperands) `)` $region attr-dict-with-keyword", traits(HasRecursiveMemoryEffects), effects(write(op, resource = "ConstructResource")))]
pub struct DeclareOp<'a> {
    #[slot(data_clause_operands_ty, name = "dataClauseOperands")]
    pub data_clause_operands: Vec<ValueId>,
    pub region: RegionId,
    pub data_clause_operands_ty: Vec<Type<'a>>,
}
