#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.verify`: Verifies the targeted ops
///
/// This transform verifies the targeted ops. If at least one op fails to
/// verify, the transform produces a definite failure.
///
/// Note: This op was designed for debugging purposes and should be used like an
/// assertion. It is intentional that this op produces a definite failure and
/// not a silenceable one. Correctness of the program should not depend on this
/// op.
///
/// This transform reads the target handle.
#[mlir::op("transform.verify", format = "$target attr-dict `:` type($target)", traits(ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait), effects(custom))]
pub struct VerifyOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'a>,
}
