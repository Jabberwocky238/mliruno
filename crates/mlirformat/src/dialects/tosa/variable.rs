#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.variable`: Defines a variable
///
/// Defines a new TOSA variable. This is a persistent mutable value across multiple
/// TOSA graph invocations. Modifications are expressed using read/write semantics.
#[mlir::op("tosa.variable", format = "$sym_name attr-dict custom<VariableOpTypeOrInitialValue>($var_shape, $type, $initial_value)", traits(TosaOp, TosaResolvableShapeOperands), ods("sym_name" = C::Str, "var_shape" = C::Elements { elem: Elem::Index, shape: None }, "type" = C::Type(None)))]
pub struct VariableOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    pub var_shape: Attribute<'a>,
    #[attr(name = "type")]
    pub type_: Attribute<'a>,
    pub initial_value: Option<Attribute<'a>>,
}
