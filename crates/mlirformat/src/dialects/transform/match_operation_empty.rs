#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.match.operation_empty`: Matches if the handle is not associated to any op
///
/// Succeeds if the handle is not associated to any op.
#[mlir::op("transform.match.operation_empty", format = "$operand_handle attr-dict `:` type($operand_handle)", traits(AtMostOneOpMatcherOpTrait), effects(custom))]
pub struct MatchOperationEmptyOp<'a> {
    #[slot(operand_handle_ty)]
    pub operand_handle: ValueId,
    pub operand_handle_ty: Type<'a>,
}
