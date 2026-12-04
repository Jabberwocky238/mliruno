#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.terminator`: Generic terminator for OpenACC regions
///
/// A terminator operation for regions that appear in the body of OpenACC
/// operation. Generic OpenACC construct regions are not expected to return any
/// value so the terminator takes no operands. The terminator op returns control
/// to the enclosing op.
#[mlir::op("acc.terminator", format = "attr-dict", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator), effects())]
pub struct TerminatorOp<'a> {
}
