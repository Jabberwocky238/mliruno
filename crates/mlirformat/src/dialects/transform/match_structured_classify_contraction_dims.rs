#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.match.structured.classify_contraction_dims`: Checks if an operation has contraction-like dimensions and returns them
///
/// Checks if the structured payload op has contraction-like dimensions as
/// follows:
///
///   C(batch, m, n) += A(batch, m, k) * B(batch, k, n)
///
/// That is:
///
///   - 'batch' are parallel dimensions used in inputs and result;
///   - 'm' are parallel dimensions used in the LHS and result;
///   - 'n' are parallel dimensions used in rhe RHS and result;
///   - 'k' are reduction dimensions present only in LHS and RHS.
///
/// Note that this doesn't check the operation in the body.
///
///
/// This op can only appear immediately inside a `transform.match.structured`
/// op and apply to its first block argument because it assumes the payload
/// to have been already checked for being a single structured op.
///
///
/// #### Return modes
///
/// Succeeds if the operation has the contraction-like dimensions, produces a
/// silenceable failure otherwise.
#[mlir::op("transform.match.structured.classify_contraction_dims", format = "$operand_handle attr-dict `:` functional-type($operand_handle, $batch $m $n $k)", results(batch, m, n, k))]
pub struct MatchStructuredClassifyContractionDimsOp<'a> {
    #[slot(operand_handle_ty)]
    pub operand_handle: ValueId,
    pub operand_handle_ty: Type<'a>,
    pub batch: Type<'a>,
    pub m: Type<'a>,
    pub n: Type<'a>,
    pub k: Type<'a>,
}
