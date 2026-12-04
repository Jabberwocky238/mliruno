#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.variable_read`: read_buffer operator
///
/// Reads the value from a pseudo-buffer resource holding a persistent mutable tensor.
#[mlir::op("tosa.variable_read", format = "$name attr-dict `:` type($output1)", results(output1), traits(TosaOp, TosaResolvableShapeOperands), ods("name" = C::Str), kinds(results = [K::Tensor]))]
pub struct VariableReadOp<'a> {
    #[attr(symbol)]
    pub name: Attribute<'a>,
    pub output1: Type<'a>,
}
