#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.loop.promote_if_one_iteration`: Promote loop if it has one iteration
///
/// Promotes the given target loop op if it has a single iteration. I.e., the
/// loop op is removed and only the body remains.
///
/// #### Return modes
///
/// This transform fails if the target is mapped to ops that are loops. Ops are
/// considered loops if they implement the `LoopLikeOpInterface`. Otherwise,
/// this transform always succeeds. The transform consumes the target handle and
/// modifies the payload.
#[mlir::op("transform.loop.promote_if_one_iteration", format = "$target attr-dict `:` type($target)")]
pub struct LoopPromoteIfOneIterationOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'a>,
}
