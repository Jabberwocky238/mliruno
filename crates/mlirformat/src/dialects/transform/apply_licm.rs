#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.apply_licm`: Move loop-invariant code out of a loop-like op
///
/// This transform moves side-effect free, loop invariant code out of the
/// targeted loop-like op. The targeted op must implement the
/// `LoopLikeOpInterface`.
///
/// Note: To move invariant ops from a loop nest, this transform must be applied
/// to each loop of the loop nest, starting with the inner-most loop.
///
/// This transform reads the target handle and modifies the payload.
#[mlir::op("transform.apply_licm", format = "`to` $target attr-dict `:` type($target)", traits(ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait), effects(custom))]
pub struct ApplyLoopInvariantCodeMotionOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'a>,
}
