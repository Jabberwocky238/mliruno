#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.variable_write`: write_buffer operator
///
/// Assigns a value to the pseudo-buffer resource holding a persistent mutable tensor.
#[mlir::op("tosa.variable_write", format = "$name attr-dict `,` $input1 `:` type($input1)", traits(TosaOp, TosaResolvableShapeOperands), ods("name" = C::Str), kinds(operands = [K::Tensor]))]
pub struct VariableWriteOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[attr(symbol)]
    pub name: Attribute<'a>,
    pub input1_ty: Type<'a>,
}
