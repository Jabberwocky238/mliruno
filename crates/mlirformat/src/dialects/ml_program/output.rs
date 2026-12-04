#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `ml_program.output`: Outputs values from a subgraph function
///
/// The `output` operation terminates a subgraph by yielding values
/// to the caller.
/// The operation takes variable number of operands and produces no results.
/// The operand number and types must match the signature of the function
/// that contains the operation.
#[mlir::op("ml_program.output", format = "attr-dict ($operands^ `:` type($operands))?", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, HasParent = [SubgraphOp], IsTerminator, ReturnLike), effects())]
pub struct OutputOp<'a> {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub operands_ty: Vec<Type<'a>>,
}
