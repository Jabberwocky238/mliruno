#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.terminator`: terminator for OpenMP regions
///
/// A terminator operation for regions that appear in the body of OpenMP
/// operation.  These regions are not expected to return any value so the
/// terminator takes no operands. The terminator op returns control to the
/// enclosing op.
#[mlir::op("omp.terminator", format = "attr-dict", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator), effects())]
pub struct TerminatorOp<'a> {
}
