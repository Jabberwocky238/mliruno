#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.rsqrt`: Elementwise 1/sqrt operator.
///
/// Elementwise reciprocal square root operation. For integer operation, a TABLE
/// should be used with the appropriate ranges.
#[mlir::op(
    "tosa.rsqrt",
    format = "$input1 attr-dict `:` functional-type($input1, $output)",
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
pub struct RsqrtOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    pub input1_ty: Type<'a>,
    pub output: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept rsqrt_accept_0 {
            input: r#"func.func @test_rsqrt(%arg0: tensor<13x21x3xf32>) -> tensor<13x21x3xf32> {
  %0 = tosa.rsqrt %arg0 : (tensor<13x21x3xf32>) -> tensor<13x21x3xf32>
  return %0 : tensor<13x21x3xf32>
}
"#,
            custom: r#"module {
  func.func @test_rsqrt(%arg0: tensor<13x21x3xf32>) -> tensor<13x21x3xf32> {
    %0 = tosa.rsqrt %arg0 : (tensor<13x21x3xf32>) -> tensor<13x21x3xf32>
    return %0 : tensor<13x21x3xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<13x21x3xf32>) -> tensor<13x21x3xf32>, sym_name = "test_rsqrt"}> ({
  ^bb0(%arg0: tensor<13x21x3xf32>):
    %0 = "tosa.rsqrt"(%arg0) : (tensor<13x21x3xf32>) -> tensor<13x21x3xf32>
    "func.return"(%0) : (tensor<13x21x3xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept rsqrt_accept_1 {
            input: r#"func.func @rsqrt_fp(%arg0: tensor<40x57x56xf32>) -> tensor<40x57x56xf32> {
  %res = tosa.rsqrt %arg0  : (tensor<40x57x56xf32>) -> tensor<40x57x56xf32>
  return %res : tensor<40x57x56xf32>
}
"#,
            custom: r#"module {
  func.func @rsqrt_fp(%arg0: tensor<40x57x56xf32>) -> tensor<40x57x56xf32> {
    %0 = tosa.rsqrt %arg0 : (tensor<40x57x56xf32>) -> tensor<40x57x56xf32>
    return %0 : tensor<40x57x56xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<40x57x56xf32>) -> tensor<40x57x56xf32>, sym_name = "rsqrt_fp"}> ({
  ^bb0(%arg0: tensor<40x57x56xf32>):
    %0 = "tosa.rsqrt"(%arg0) : (tensor<40x57x56xf32>) -> tensor<40x57x56xf32>
    "func.return"(%0) : (tensor<40x57x56xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
