#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.yield`: loop yield and termination operation
///
/// "omp.yield" yields SSA values from the OpenMP dialect op region and
/// terminates the region. The semantics of how the values are yielded is
/// defined by the parent operation.
#[mlir::op("omp.yield", format = "( `(` $results^ `:` type($results) `)` )? attr-dict", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, HasParent = [AtomicUpdateOp, AtomicCompareOp, DeclareReductionOp, LoopNestOp, PrivateClauseOp, IteratorOp], IsTerminator, ReturnLike), effects())]
pub struct YieldOp<'a> {
    #[slot(results_ty)]
    pub results: Vec<ValueId>,
    pub results_ty: Vec<Type<'a>>,
}
