#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.match.structured.result`: Captures the result of a structured payload operation in an op or value handle
///
/// Produces a transform dialect value handle associated with the payload value
/// defined as a result of the payload operation associated with the operand
/// handle, or an operation handle to an operation using the produced result
/// with additional constraints specified by the attributes as follows.
///
///   * If `any` is specified, binds the resulting handle to any operation using
///     the result and succeeds.
///   * If `single` is specified, binds the resulting handle to the only
///     operation using the result or fails if there is more than one (or no)
///     such operation.
///
/// The number of the result is specified as `position` attribute. It may take
/// positive and negative values. Negative values are interpreted as counting
/// results from backwards, e.g., `-1` means the last result and `-2` means the
/// second-to-last result. In any case, the position must be in bounds for the
/// given payload operation. A silenceable failure is produced for out-of-bounds
/// positions.
///
///
/// This op can only appear immediately inside a `transform.match.structured`
/// op and apply to its first block argument because it assumes the payload
/// to have been already checked for being a single structured op.
///
///
/// #### Return modes
///
/// Succeeds if the position is in bounds and if the user operation could be
/// found when requested. Produces a silenceable failure otherwise.
#[mlir::op("transform.match.structured.result", format = "$operand_handle `[` $position `]` (`any` $any^)? (`single` $single^)?attr-dict `:` functional-type($operand_handle, $result)", results(result))]
pub struct MatchStructuredResultOp<'a> {
    #[slot(operand_handle_ty)]
    pub operand_handle: ValueId,
    #[attr(int = "i64")]
    pub position: Attribute<'a>,
    pub any: bool,
    pub single: bool,
    pub operand_handle_ty: Type<'a>,
    pub result: Type<'a>,
}
