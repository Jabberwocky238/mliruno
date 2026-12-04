#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.tanh`: Computes elementwise hyperbolic tangent of input.
///
/// Parameterized hyperbolic tangent: $ tanh(x) = \frac{1 - e^{-2x}}{1 + e^{-2x}} $.
///
/// For quantized integer data types, the TABLE operator should be used instead.
/// Each implementation may choose an appropriate TABLE given the scale and zero
/// point of the input data. Eight or sixteen bit precision tables may be used
/// based on the input tensor to the tanh function.
#[mlir::op(
    "tosa.tanh",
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
pub struct TanhOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub input_ty: Type<'a>,
    pub output: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tanh_accept_0 {
            input: r#"func.func @test_tanh(%arg0: tensor<13x21x3xf32>) -> tensor<13x21x3xf32> {
  %0 = tosa.tanh %arg0 : (tensor<13x21x3xf32>) -> tensor<13x21x3xf32>
  return %0 : tensor<13x21x3xf32>
}
"#,
            custom: r#"module {
  func.func @test_tanh(%arg0: tensor<13x21x3xf32>) -> tensor<13x21x3xf32> {
    %0 = tosa.tanh %arg0 : (tensor<13x21x3xf32>) -> tensor<13x21x3xf32>
    return %0 : tensor<13x21x3xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<13x21x3xf32>) -> tensor<13x21x3xf32>, sym_name = "test_tanh"}> ({
  ^bb0(%arg0: tensor<13x21x3xf32>):
    %0 = "tosa.tanh"(%arg0) : (tensor<13x21x3xf32>) -> tensor<13x21x3xf32>
    "func.return"(%0) : (tensor<13x21x3xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tanh_accept_1 {
            input: r#"func.func @tanh_fp(%arg0: tensor<46x50x36xf16>) -> tensor<46x50x36xf16> {
  %res = tosa.tanh %arg0  : (tensor<46x50x36xf16>) -> tensor<46x50x36xf16>
  return %res : tensor<46x50x36xf16>
}
"#,
            custom: r#"module {
  func.func @tanh_fp(%arg0: tensor<46x50x36xf16>) -> tensor<46x50x36xf16> {
    %0 = tosa.tanh %arg0 : (tensor<46x50x36xf16>) -> tensor<46x50x36xf16>
    return %0 : tensor<46x50x36xf16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<46x50x36xf16>) -> tensor<46x50x36xf16>, sym_name = "tanh_fp"}> ({
  ^bb0(%arg0: tensor<46x50x36xf16>):
    %0 = "tosa.tanh"(%arg0) : (tensor<46x50x36xf16>) -> tensor<46x50x36xf16>
    "func.return"(%0) : (tensor<46x50x36xf16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
