#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.match.operation_name`: Matches a single operation of one of the given kinds
///
/// Succeeds if the operation associated with the operand handle has one of the
/// given operation names. Produces a silenceable failure otherwise.
///
/// If more than one payload operation is associated with the operand handle,
/// produces a definite failure.
#[mlir::op("transform.match.operation_name", format = "$operand_handle $op_names attr-dict `:` type($operand_handle)", traits(SingleOpMatcherOpTrait), effects(custom))]
pub struct MatchOperationNameOp<'a> {
    #[slot(operand_handle_ty)]
    pub operand_handle: ValueId,
    pub op_names: Attribute<'a>,
    pub operand_handle_ty: Type<'a>,
}
