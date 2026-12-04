#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.get_type`: Get a parameter containing the type of the given value
///
/// This operation creates a new Transform parameter containing the
/// type(s) of the value(s) associated with the operand handle.
///
/// This transform never fails.
#[mlir::op("transform.get_type", format = "(`elemental` $elemental^)? $value attr-dict `:`functional-type($value, $type_param)", results(type_param), effects(custom), ods("elemental" = C::Unit))]
pub struct GetTypeOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    pub elemental: bool,
    pub value_ty: Type<'a>,
    pub type_param: Type<'a>,
}
