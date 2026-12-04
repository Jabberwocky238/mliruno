#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.sigmoid`: Computes elementwise sigmoid of input.
///
/// Applies the sigmoid logistic function to each element of the input tensor:
/// $ sigmoid(x) = \frac{1}{1 + e^{-x}} $.
///
/// For quantized integer data types, the TABLE operator should be used instead.
/// Each implementation may choose an appropriate TABLE given the scale and zero
/// point of the input data. Eight or sixteen bit precision tables may be used
/// based on the input tensor to the sigmoid function.
#[mlir::op(
    "tosa.sigmoid",
    format = "$input attr-dict `:` functional-type($input, $output)",
    results(output),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        ResultsBroadcastableShape,
        SameOperandsAndResultElementType,
        SameOperandsAndResultRank,
        SameOperandsAndResultShape,
        TosaElementwiseOperator,
        TosaOp,
        TosaResolvableShapeOperands
    ),
    effects(),
    kinds(
        operands = [K::Tensor],
        results = [K::Tensor]
    ),
    types(
        "input" = Tp::And(&[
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
pub struct SigmoidOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub input_ty: Type<'a>,
    pub output: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept sigmoid_accept_0 {
            input: r#"func.func @test_sigmoid(%arg0: tensor<13x21x3xf32>) -> tensor<13x21x3xf32> {
  %0 = tosa.sigmoid %arg0 : (tensor<13x21x3xf32>) -> tensor<13x21x3xf32>
  return %0 : tensor<13x21x3xf32>
}
"#,
            custom: r#"module {
  func.func @test_sigmoid(%arg0: tensor<13x21x3xf32>) -> tensor<13x21x3xf32> {
    %0 = tosa.sigmoid %arg0 : (tensor<13x21x3xf32>) -> tensor<13x21x3xf32>
    return %0 : tensor<13x21x3xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<13x21x3xf32>) -> tensor<13x21x3xf32>, sym_name = "test_sigmoid"}> ({
  ^bb0(%arg0: tensor<13x21x3xf32>):
    %0 = "tosa.sigmoid"(%arg0) : (tensor<13x21x3xf32>) -> tensor<13x21x3xf32>
    "func.return"(%0) : (tensor<13x21x3xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sigmoid_accept_1 {
            input: r#"func.func @sigmoid_fp(%arg0: tensor<28x43x45xf32>) -> tensor<28x43x45xf32> {
  %res = tosa.sigmoid %arg0  : (tensor<28x43x45xf32>) -> tensor<28x43x45xf32>
  return %res : tensor<28x43x45xf32>
}
"#,
            custom: r#"module {
  func.func @sigmoid_fp(%arg0: tensor<28x43x45xf32>) -> tensor<28x43x45xf32> {
    %0 = tosa.sigmoid %arg0 : (tensor<28x43x45xf32>) -> tensor<28x43x45xf32>
    return %0 : tensor<28x43x45xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<28x43x45xf32>) -> tensor<28x43x45xf32>, sym_name = "sigmoid_fp"}> ({
  ^bb0(%arg0: tensor<28x43x45xf32>):
    %0 = "tosa.sigmoid"(%arg0) : (tensor<28x43x45xf32>) -> tensor<28x43x45xf32>
    "func.return"(%0) : (tensor<28x43x45xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
