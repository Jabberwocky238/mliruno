#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.apply_dce`: Eliminate dead operations in the body of the target op
///
/// This transform applies dead code elimination (DCE) to the body of the
/// targeted op.
///
/// Note: "transform.apply_patterns" with an empty region can also be used to
/// remove dead ops. However, that op applies additional simplifications such as
/// op folding and region simplification.
///
/// This transform reads the target handle and modifies the payload. Note that
/// this transform may silently remove payload ops from handles.
#[mlir::op("transform.apply_dce", format = "`to` $target attr-dict `:` type($target)", traits(ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait), effects(custom))]
pub struct ApplyDeadCodeEliminationOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'a>,
}
