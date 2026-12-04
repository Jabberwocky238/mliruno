#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `linalg.index`: linalg index operation
///
/// The `linalg.index` operation returns the iteration index of the immediately
/// enclosing linalg structured operation for the iteration dimension `dim`. The
/// `dim` attribute specifies the position of the accessed dimension in the
/// indexing map domain.
///
/// Example:
///
/// ```mlir
/// #map = affine_map<(i, j) -> (i, j)>
/// linalg.generic {indexing_maps = [#map, #map],
///                 iterator_types = ["parallel", "parallel"]}
///   outs(%I, %J : memref<?x?xindex>, memref<?x?xindex>) {
///   ^bb0(%arg0 : index, %arg1 : index):
///   // Access the outer iteration dimension i
///   %i = linalg.index 0 : index
///   // Access the inner iteration dimension j
///   %j = linalg.index 1 : index
///   linalg.yield %i, %j : index, index
/// }
/// ```
///
/// This may lower to IR resembling:
///
/// ```mlir
/// %0 = dim %I, %c0 : memref<?x?xindex>
/// %1 = dim %I, %c1 : memref<?x?xindex>
/// scf.for %i = %c0 to %0 step %c1 {
///   scf.for %j = %c0 to %1 step %c1 {
///     store %i, %I[%i, %j] : memref<?x?xindex>
///     store %j, %J[%i, %j] : memref<?x?xindex>
///   }
/// }
/// ```
#[mlir::op("linalg.index", format = "$dim attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(results = [K::Index]))]
pub struct IndexOp<'a> {
    #[attr(int = "i64")]
    pub dim: Attribute<'a>,
    #[dtype(is = index)]
    pub result: Type<'a>,
}
