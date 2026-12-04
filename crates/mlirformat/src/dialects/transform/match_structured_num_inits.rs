#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.match.structured.num_inits`: Captures the number of init(outs) operands of a structuredoperation as parameter
///
/// Produces a transform dialect parameter value associated with an integer
/// attribute containing the number of init(outs) operands of the payload
/// operation associated with the operand handle.
///
///
/// This op can only appear immediately inside a `transform.match.structured`
/// op and apply to its first block argument because it assumes the payload
/// to have been already checked for being a single structured op.
///
///
/// #### Return modes
///
/// Succeeds if the operand is associated with exactly one structured payload
/// operation. Produces a silenceable failure otherwise.
#[mlir::op("transform.match.structured.num_inits", format = "$operand_handle attr-dict `:` functional-type($operand_handle, $result)", results(result))]
pub struct MatchStructuredNumInitsOp<'a> {
    #[slot(operand_handle_ty)]
    pub operand_handle: ValueId,
    pub operand_handle_ty: Type<'a>,
    pub result: Type<'a>,
}
