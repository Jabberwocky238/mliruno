#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.get_consumers_of_result`: Get handle to the consumers of this operation's result number
///
/// The handle defined by this Transform op corresponds to all operations that
/// consume the SSA value defined by the `target` and `result_number`
/// arguments.
/// This operation applies to a single payload operation, otherwise it produces
/// a definite failure.
/// The return handle points to the consuming operations operations, which can
/// be empty.
#[mlir::op("transform.get_consumers_of_result", format = "$target `[` $result_number `]` attr-dict `:` functional-type($target, $consumers)", results(consumers), traits(NavigationTransformOpTrait), effects(custom), ods("result_number" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: None }))]
pub struct GetConsumersOfResult<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(int = "i64")]
    pub result_number: Attribute<'a>,
    pub target_ty: Type<'a>,
    pub consumers: Type<'a>,
}
