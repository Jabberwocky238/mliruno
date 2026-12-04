#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.identity`: Identity operator.
///
/// Returns a tensor with the same shape, type, and contents as the input.
#[mlir::op(
    "tosa.identity",
    format = "$input1 attr-dict `:` functional-type($input1, $output)",
    results(output),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        TosaOp,
        TosaResolvableShapeOperands
    ),
    effects(),
    kinds(
        operands = [K::Tensor],
        results = [K::Tensor]
    ),
    types(
        "input1" = Tp::And(&[
            Tp::Tensor,
            Tp::Or(&[
                Tp::And(&[
                    Tp::RankedTensor,
                    Tp::DimsNonZero
                ]),
                Tp::UnrankedTensor
            ])
        ]),
        "output" = Tp::And(&[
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
pub struct IdentityOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    pub input1_ty: Type<'a>,
    pub output: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept identity_accept_0 {
            input: r#"func.func @identity_int(%arg0: tensor<2x3xi8>) -> tensor<2x3xi8> {
  %res = tosa.identity %arg0 : (tensor<2x3xi8>) -> tensor<2x3xi8>
  return %res : tensor<2x3xi8>
}
"#,
            custom: r#"module {
  func.func @identity_int(%arg0: tensor<2x3xi8>) -> tensor<2x3xi8> {
    %0 = tosa.identity %arg0 : (tensor<2x3xi8>) -> tensor<2x3xi8>
    return %0 : tensor<2x3xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<2x3xi8>) -> tensor<2x3xi8>, sym_name = "identity_int"}> ({
  ^bb0(%arg0: tensor<2x3xi8>):
    %0 = "tosa.identity"(%arg0) : (tensor<2x3xi8>) -> tensor<2x3xi8>
    "func.return"(%0) : (tensor<2x3xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept identity_accept_1 {
            input: r#"func.func @test_identity(%arg0: tensor<13x21x3xi32>) -> tensor<13x21x3xi32> {
  %0 = tosa.identity %arg0 : (tensor<13x21x3xi32>) -> tensor<13x21x3xi32>
  return %0 : tensor<13x21x3xi32>
}
"#,
            custom: r#"module {
  func.func @test_identity(%arg0: tensor<13x21x3xi32>) -> tensor<13x21x3xi32> {
    %0 = tosa.identity %arg0 : (tensor<13x21x3xi32>) -> tensor<13x21x3xi32>
    return %0 : tensor<13x21x3xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<13x21x3xi32>) -> tensor<13x21x3xi32>, sym_name = "test_identity"}> ({
  ^bb0(%arg0: tensor<13x21x3xi32>):
    %0 = "tosa.identity"(%arg0) : (tensor<13x21x3xi32>) -> tensor<13x21x3xi32>
    "func.return"(%0) : (tensor<13x21x3xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept identity_accept_2 {
            input: r#"func.func @test_convert_input_parameters(%arg0: tensor<1x3xf64>) -> tensor<1x3xf32> {
  %0 = tosa.identity %arg0 : (tensor<1x3xf64>) -> tensor<1x3xf64>
  %1 = tosa.cast %0 : (tensor<1x3xf64>) -> tensor<1x3xf32>
  return %1 : tensor<1x3xf32>
}
"#,
            custom: r#"module {
  func.func @test_convert_input_parameters(%arg0: tensor<1x3xf64>) -> tensor<1x3xf32> {
    %0 = tosa.identity %arg0 : (tensor<1x3xf64>) -> tensor<1x3xf64>
    %1 = tosa.cast %0 : (tensor<1x3xf64>) -> tensor<1x3xf32>
    return %1 : tensor<1x3xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x3xf64>) -> tensor<1x3xf32>, sym_name = "test_convert_input_parameters"}> ({
  ^bb0(%arg0: tensor<1x3xf64>):
    %0 = "tosa.identity"(%arg0) : (tensor<1x3xf64>) -> tensor<1x3xf64>
    %1 = "tosa.cast"(%0) : (tensor<1x3xf64>) -> tensor<1x3xf32>
    "func.return"(%1) : (tensor<1x3xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
