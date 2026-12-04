#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.get_parent_op`: Gets handles to the closest parent ops
///
/// The handle defined by this Transform op corresponds to the parents of the
/// targeted payload ops (in the same order).
///
/// Requirements that parent ops must fulfill can be optionally specified. In
/// that case for each target op, the closest parent op that fulfills all
/// requirements, is returned.
/// - `isolated_from_above`: the parent op must be isolated from above
/// - `allow_empty_results`: get_parent_op is allowed to return an empty list
///   and still succeeds. In such a case, if `get_parent_op` fails for any
///   operation in the list, the entire transform returns an empty handle.
/// - `op_name`: the parent op must have the specified name
/// - `nth_parent`: get the n-th parent of that satisfies the above requirements
///
/// If `deduplicate` is set, the result handle does not contain any duplicate
/// ops. For example, given the list
/// "(childof(A), childof(B), childof(B), childof(A), childof(B))", the
/// resulting list will be just "(A, B)". Note that no other semantic ordering
/// is applied, e.g., "B" may itself be a parent of "A". This may have an impact
/// on the further transformation applied to the handle produced here.
///
/// If any of the given Payload IR ops has no such suitable parent, then:
///   - if `allow_empty_results` is set, the result handle is empty
///   - otherwise, the transformation produces a silenceable failure.
#[mlir::op("transform.get_parent_op", format = "$target attr-dict `:` functional-type($target, $parent)", results(parent), traits(NavigationTransformOpTrait), effects(custom), ods("isolated_from_above" = C::Unit, "allow_empty_results" = C::Unit, "op_name" = C::Str, "deduplicate" = C::Unit, "nth_parent" = C::Int { width: 64, sign: Sign::Signless, min: Some(1), cases: None }))]
pub struct GetParentOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    pub isolated_from_above: bool,
    pub allow_empty_results: bool,
    pub op_name: Option<Attribute<'a>>,
    pub deduplicate: bool,
    #[attr(int = "i64", default = "1")]
    pub nth_parent: Option<Attribute<'a>>,
    pub target_ty: Type<'a>,
    pub parent: Type<'a>,
}
