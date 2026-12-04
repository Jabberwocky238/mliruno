#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.apply_patterns`: Greedily applies patterns to the body of the targeted op
///
/// This transform greedily applies the specified patterns to the body of the
/// targeted op until a fixpoint was reached. Patterns are not applied to the
/// targeted op itself.
///
/// The patterns that should be applied are specified in the graph region of
/// this op. They must implement the `PatternDescriptorOpInterface`. The order
/// in which patterns are applied is unspecified; i.e., the ordering of ops in
/// the region of this op is irrelevant.
///
/// If `apple_cse` is set, the greedy pattern rewrite is interleaved with
/// common subexpression elimination (CSE): both are repeated until a fixpoint
/// is reached.
///
/// This transform only reads the target handle and modifies the payload. If a
/// pattern erases or replaces a tracked op, the mapping is updated accordingly.
///
/// Only replacements via `RewriterBase::replaceOp` or `replaceOpWithNewOp` are
/// considered "payload op replacements". Furthermore, only if the replacement
/// values are defined by the same op and that op has the same type as the
/// original op, the mapping is updated. Otherwise, this transform produces a
/// silenceable failure. More details can be found at the documentation site of
/// `TrackingListener`.
///
/// This transform also produces a silenceable failure if the pattern
/// application did not converge within the default number of
/// iterations/rewrites of the greedy pattern rewrite driver.
#[mlir::op("transform.apply_patterns", format = "`to` $target $patterns attr-dict `:` type($target)", traits(HasOnlyGraphRegion, NoTerminator, ReportTrackingListenerFailuresOpTrait, SingleBlock, TransformEachOpTrait), effects(custom), ods("apply_cse" = C::Unit, "max_iterations" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: None }, "max_num_rewrites" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: None }))]
pub struct ApplyPatternsOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    pub apply_cse: bool,
    #[attr(int = "i64")]
    pub max_iterations: Option<Attribute<'a>>,
    #[attr(int = "i64")]
    pub max_num_rewrites: Option<Attribute<'a>>,
    pub patterns: RegionId,
    pub target_ty: Type<'a>,
}
