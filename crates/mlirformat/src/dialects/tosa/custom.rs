#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.custom`: Custom operator wrapper for Tosa
///
/// Hardware implementing TOSA may choose to add additional custom operators
/// that are not expressed in the existing TOSA operations. These operators are
/// not expected to be portable across TOSA implementations. The input and
/// output signatures must be expressed in the corresponding TOSA node.
///
/// `operator_name` is a string that tells the backend which custom operator is
/// being called.
///
/// `domain_name` is a string identifier which can help avoid name collisions on
/// the identifier field.
///
/// `implementation_attrs` is a string which is a backend and identifier specific
/// set of attributes to the custom operator.
///
/// `input_list` is the set of tensor inputs to the custom operator.
///
/// `output_list` is the list of tensors returned by the operator. The number of operators
/// is backend specific.
///
/// Example:
///
/// ```mlir
/// %out = tosa.custom %in {domain_name = "tosa_mlir_test", operator_name =
///        "custom_test", implementation_attrs = ""}: (tensor<10xi32>) ->
///        (tensor<10xi32>)
/// ```
#[mlir::op("tosa.custom", format = "$input_list attr-dict `:` functional-type($input_list, $output_list)", results(output_list), traits(TosaOp, TosaResolvableShapeOperands), ods("operator_name" = C::Str, "domain_name" = C::Str, "implementation_attrs" = C::Str))]
pub struct CustomOp<'a> {
    #[slot(input_list_ty)]
    pub input_list: Vec<ValueId>,
    pub operator_name: Attribute<'a>,
    pub domain_name: Attribute<'a>,
    pub implementation_attrs: Attribute<'a>,
    pub input_list_ty: Vec<Type<'a>>,
    pub output_list: Vec<Type<'a>>,
}
