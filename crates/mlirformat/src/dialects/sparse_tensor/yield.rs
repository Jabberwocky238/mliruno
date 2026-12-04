#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `sparse_tensor.yield`: Yield from sparse_tensor set-like operations
///
/// Yields a value from within a `binary`, `unary`, `reduce`,
/// `select` or `foreach` block.
///
/// Example:
///
/// ```mlir
/// %0 = sparse_tensor.unary %a : i64 to i64 {
///   present={
///     ^bb0(%arg0: i64):
///       %cst = arith.constant 1 : i64
///       %ret = arith.addi %arg0, %cst : i64
///       sparse_tensor.yield %ret : i64
///   }
/// }
/// ```
#[mlir::op("sparse_tensor.yield", format = "$results attr-dict `:` type($results)", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, HasParent = [BinaryOp, UnaryOp, ReduceOp, SelectOp, ForeachOp, crate::dialects::sparse_tensor::IterateOp, crate::dialects::sparse_tensor::CoIterateOp], IsTerminator), effects())]
pub struct YieldOp<'a> {
    #[slot(results_ty)]
    pub results: Vec<ValueId>,
    pub results_ty: Vec<Type<'a>>,
}
