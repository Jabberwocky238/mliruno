#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.split_handle`: Splits a handle or parameter into multiple values
///
/// Splits `handle` into one or multiple handles, as specified by the number
/// of results of this operation. `handle` should be mapped to as many payload
/// ops, values or parameteres as there are results. Otherwise, this transform
/// will fail producing a silenceable failure by default. Each result handle
/// is mapped to exactly one payload unless specified otherwise by attributes
/// described below. The order of the payloads is preserved,  i.e., the i-th
/// payload is mapped to the i-th result handle.
///
/// This operation is useful for ensuring a statically known number of
/// payloads are tracked by the source `handle` and to extract them into
/// individual handles that can be further manipulated in isolation.
///
/// If there are more payloads than results, the remaining payloads are mapped to
/// the result with index `overflow_result`. If no `overflow_result` is
/// specified, the transform produces a silenceable failure.
///
/// If there are fewer payload ops than results, the transform produces a
/// silenceable failure if `fail_on_payload_too_small` is set to "true".
/// Otherwise, it succeeds and the remaining result handles are not mapped to
/// anything. It also succeeds if `handle` is empty and
/// `pass_through_empty_handle` is set to "true", regardless of
/// `fail_on_payload_too_small`.
#[mlir::op("transform.split_handle", format = "$handle attr-dict `:` functional-type($handle, $results)", results(results), traits(FunctionalStyleTransformOpTrait), effects(custom), ods("pass_through_empty_handle" = C::Bool, "fail_on_payload_too_small" = C::Bool, "overflow_result" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: None }))]
pub struct SplitHandleOp<'a> {
    #[slot(handle_ty)]
    pub handle: ValueId,
    #[attr(default = "true")]
    pub pass_through_empty_handle: Option<Attribute<'a>>,
    #[attr(default = "true")]
    pub fail_on_payload_too_small: Option<Attribute<'a>>,
    #[attr(int = "i64")]
    pub overflow_result: Option<Attribute<'a>>,
    pub handle_ty: Type<'a>,
    pub results: Vec<Type<'a>>,
}
