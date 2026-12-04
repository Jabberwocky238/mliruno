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
#[mlir::op(
    "tosa.custom",
    format = "$input_list attr-dict `:` functional-type($input_list, $output_list)",
    results(output_list),
    traits(
        TosaOp,
        TosaResolvableShapeOperands
    ),
    ods(
        "operator_name" = C::Str,
        "domain_name" = C::Str,
        "implementation_attrs" = C::Str
    ),
    types(
        "input_list" = Tp::And(&[
            Tp::Tensor,
            Tp::Or(&[
                Tp::And(&[
                    Tp::RankedTensor,
                    Tp::DimsNonZero
                ]),
                Tp::UnrankedTensor
            ])
        ]),
        "output_list" = Tp::And(&[
            Tp::Tensor,
            Tp::Or(&[
                Tp::And(&[
                    Tp::RankedTensor,
                    Tp::DimsNonZero
                ]),
                Tp::UnrankedTensor
            ])
        ])
    )
)]
pub struct CustomOp<'a> {
    #[slot(input_list_ty)]
    pub input_list: Vec<ValueId>,
    pub operator_name: Attribute<'a>,
    pub domain_name: Attribute<'a>,
    pub implementation_attrs: Attribute<'a>,
    pub input_list_ty: Vec<Type<'a>>,
    pub output_list: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept custom_accept_0 {
            input: r#"func.func @zero_results(%arg0: tensor<1x16xf32>) {
  tosa.custom %arg0 {domain_name = "test", implementation_attrs = "{}", operator_name = "NoResult"} : (tensor<1x16xf32>) -> ()
  return
}
"#,
            custom: r#"module {
  func.func @zero_results(%arg0: tensor<1x16xf32>) {
    tosa.custom %arg0 {domain_name = "test", implementation_attrs = "{}", operator_name = "NoResult"} : (tensor<1x16xf32>) -> ()
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x16xf32>) -> (), sym_name = "zero_results"}> ({
  ^bb0(%arg0: tensor<1x16xf32>):
    "tosa.custom"(%arg0) <{domain_name = "test", implementation_attrs = "{}", operator_name = "NoResult"}> : (tensor<1x16xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept custom_accept_1 {
            input: r#"func.func @empty_strings(%arg0: tensor<1x16xf32>) -> tensor<1x16xf32> {
  %0 = tosa.custom %arg0 {domain_name = "my:custom", implementation_attrs = "", operator_name = ""} : (tensor<1x16xf32>) -> tensor<1x16xf32>
  return %0 : tensor<1x16xf32>
}
"#,
            custom: r#"module {
  func.func @empty_strings(%arg0: tensor<1x16xf32>) -> tensor<1x16xf32> {
    %0 = tosa.custom %arg0 {domain_name = "my:custom", implementation_attrs = "", operator_name = ""} : (tensor<1x16xf32>) -> tensor<1x16xf32>
    return %0 : tensor<1x16xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x16xf32>) -> tensor<1x16xf32>, sym_name = "empty_strings"}> ({
  ^bb0(%arg0: tensor<1x16xf32>):
    %0 = "tosa.custom"(%arg0) <{domain_name = "my:custom", implementation_attrs = "", operator_name = ""}> : (tensor<1x16xf32>) -> tensor<1x16xf32>
    "func.return"(%0) : (tensor<1x16xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept custom_accept_2 {
            input: r#"func.func @test_custom(%arg0: tensor<10xi32>) -> tensor<10xi32> {
  %0 = tosa.custom %arg0 {operator_name="custom_test", domain_name="tosa.mlir_test", implementation_attrs="" } : (tensor<10xi32>) -> (tensor<10xi32>)
  return %0 : tensor<10xi32>
}
"#,
            custom: r#"module {
  func.func @test_custom(%arg0: tensor<10xi32>) -> tensor<10xi32> {
    %0 = tosa.custom %arg0 {domain_name = "tosa.mlir_test", implementation_attrs = "", operator_name = "custom_test"} : (tensor<10xi32>) -> tensor<10xi32>
    return %0 : tensor<10xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<10xi32>) -> tensor<10xi32>, sym_name = "test_custom"}> ({
  ^bb0(%arg0: tensor<10xi32>):
    %0 = "tosa.custom"(%arg0) <{domain_name = "tosa.mlir_test", implementation_attrs = "", operator_name = "custom_test"}> : (tensor<10xi32>) -> tensor<10xi32>
    "func.return"(%0) : (tensor<10xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept custom_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x16xf32>) -> (), sym_name = "zero_results"}> ({
  ^bb0(%arg0: tensor<1x16xf32>):
    "tosa.custom"() <{domain_name = "test", implementation_attrs = "{}", operator_name = "NoResult"}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @zero_results(%arg0: tensor<1x16xf32>) {
    tosa.custom  {domain_name = "test", implementation_attrs = "{}", operator_name = "NoResult"} : () -> ()
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x16xf32>) -> (), sym_name = "zero_results"}> ({
  ^bb0(%arg0: tensor<1x16xf32>):
    "tosa.custom"() <{domain_name = "test", implementation_attrs = "{}", operator_name = "NoResult"}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
