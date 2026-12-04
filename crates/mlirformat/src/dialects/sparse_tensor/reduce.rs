#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `sparse_tensor.reduce`: Custom reduction operation utilized within linalg.generic
///
/// Defines a computation with a `linalg.generic` operation that takes two
/// operands and an identity value and reduces all stored values down to a
/// single result based on the computation in the region.
///
/// The region must contain exactly one block taking two arguments. The block
/// must end with a sparse_tensor.yield and the output must match the input
/// argument types.
///
/// Note that this operation is only required for custom reductions beyond
/// the standard reduction operations (add, sub, or, xor) that can be
/// sparsified by merely reducing the stored values. More elaborate reduction
/// operations (mul, and, min, max, etc.) would need to account for implicit
/// zeros as well. They can still be handled using this custom reduction
/// operation. The `linalg.generic` `iterator_types` defines which indices
/// are being reduced. When the associated operands are used in an operation,
/// a reduction will occur. The use of this explicit `reduce` operation
/// is not required in most cases.
///
/// Example of Matrix->Vector reduction using max(product(x_i), 100):
///
/// ```mlir
/// %cf1 = arith.constant 1.0 : f64
/// %cf100 = arith.constant 100.0 : f64
/// %C = tensor.empty(...)
/// %0 = linalg.generic #trait
///    ins(%A: tensor<?x?xf64, #SparseMatrix>)
///   outs(%C: tensor<?xf64, #SparseVector>) {
///   ^bb0(%a: f64, %c: f64) :
///     %result = sparse_tensor.reduce %c, %a, %cf1 : f64 {
///         ^bb0(%arg0: f64, %arg1: f64):
///           %0 = arith.mulf %arg0, %arg1 : f64
///           %cmp = arith.cmpf "ogt", %0, %cf100 : f64
///           %ret = arith.select %cmp, %cf100, %0 : f64
///           sparse_tensor.yield %ret : f64
///       }
///     linalg.yield %result : f64
/// } -> tensor<?xf64, #SparseVector>
/// ```
#[mlir::op("sparse_tensor.reduce", format = "$x `,` $y `,` $identity attr-dict `:` type($output) $region", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects())]
pub struct ReduceOp<'a> {
    #[slot(output)]
    pub x: ValueId,
    #[slot(output)]
    pub y: ValueId,
    #[slot(output)]
    pub identity: ValueId,
    pub region: RegionId,
    pub output: Type<'a>,
}
