#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.apply_cse`: Eliminate common subexpressions in the body of the target op
///
/// This transform applies common subexpression elimination (CSE) to the body
/// of the targeted op.
///
/// This transform reads the target handle and modifies the payload. Existing
/// handles to operations inside of the targeted op are retained and updated if
/// necessary. Note that this can lead to situations where a handle, that was
/// previously mapped to multiple distinct (but equivalent) operations, is now
/// mapped to the same operation multiple times.
#[mlir::op("transform.apply_cse", format = "`to` $target attr-dict `:` type($target)", traits(ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait), effects(custom))]
pub struct ApplyCommonSubexpressionEliminationOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'a>,
}
