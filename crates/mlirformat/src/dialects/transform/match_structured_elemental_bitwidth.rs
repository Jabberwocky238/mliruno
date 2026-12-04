#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.match.structured.elemental_bitwidth`: Captures the bitwidth of the value's elemental type as a parameter
///
/// Produces a transform dialect parameter associated with the bitwidth of the
/// elemental type of the payload value passed as the operand.
/// This op can only appear immediately inside a `transform.match.structured`
/// op and apply to its first block argument because it assumes the payload
/// to have been already checked for being a single structured op.
///
///
/// #### Return modes
///
/// Succeeds if the operand is associated with exactly one payload value of
/// `ShapedType`. Produces a silenceable failure otherwise.
#[mlir::op("transform.match.structured.elemental_bitwidth", format = "$operand_handle attr-dict `:` functional-type($operand_handle, $result)", results(result))]
pub struct MatchStructuredElementalBitwidthOp<'a> {
    #[slot(operand_handle_ty)]
    pub operand_handle: ValueId,
    pub operand_handle_ty: Type<'a>,
    pub result: Type<'a>,
}
