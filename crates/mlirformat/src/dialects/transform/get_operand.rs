#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.get_operand`: Get a handle to the operand(s) of the targeted op
///
/// The handle defined by this Transform op corresponds to the operands of the
/// given `target` operation specified by the given set of positions. There are
/// three possible modes:
///
///  - Position list directly, i.e. `%target[0, 1, 2]`. This will return the
///    operands at the specified positions.
///  - Inverted position list, i.e. `%target[except(0, 1, 2)]`. This will return
///    all operands except those at the given positions.
///  - All, i.e. `%target[all]`. This will return all operands of the operation.
///
/// This transform produces a silenceable failure if any of the operand indices
/// exceeds the number of operands in the target. It reads the target handle and
/// produces the result handle.
#[mlir::op("transform.get_operand", format = "$target `[`custom<TransformMatchDims>($raw_position_list, $is_inverted, $is_all)`]` attr-dict `:` functional-type($target, $result)", results(result), traits(NavigationTransformOpTrait), effects(custom), ods("raw_position_list" = C::DenseArray { elem: Elem::Int(64), order: None, min: None }, "is_inverted" = C::Unit, "is_all" = C::Unit))]
pub struct GetOperandOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(dense = "i64")]
    pub raw_position_list: Attribute<'a>,
    pub is_inverted: bool,
    pub is_all: bool,
    pub target_ty: Type<'a>,
    pub result: Type<'a>,
}
