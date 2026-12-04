#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.get_result`: Get a handle to the result(s) of the targeted op
///
/// The handle defined by this Transform op correspond to the OpResults of the
/// given `target` operation. Optionally `result_number` can be specified to
/// select a specific result.
///
/// This transform fails silently if the targeted operation does not have enough
/// results. It reads the target handle and produces the result handle.
///
/// The handle defined by this Transform op corresponds to the results of the
/// given `target` operation specified by the given set of positions. There are
/// three possible modes:
///
///  - Position list directly, i.e. `%target[0, 1, 2]`. This will return the
///    results at the specified positions.
///  - Inverted position list, i.e. `%target[except(0, 1, 2)]`. This will return
///    all results except those at the given positions.
///  - All, i.e. `%target[all]`. This will return all results of the operation.
///
/// This transform produces a silenceable failure if any of the result indices
/// exceeds the number of results returned by the target. It reads the target
/// handle and produces the result handle.
#[mlir::op("transform.get_result", format = "$target `[`custom<TransformMatchDims>($raw_position_list, $is_inverted, $is_all)`]` attr-dict `:` functional-type($target, $result)", results(result), traits(NavigationTransformOpTrait), effects(custom), ods("raw_position_list" = C::DenseArray { elem: Elem::Int(64), order: None, min: None }, "is_inverted" = C::Unit, "is_all" = C::Unit))]
pub struct GetResultOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(dense = "i64")]
    pub raw_position_list: Attribute<'a>,
    pub is_inverted: bool,
    pub is_all: bool,
    pub target_ty: Type<'a>,
    pub result: Type<'a>,
}
