#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.reciprocal`: Elementwise reciprocal operator.
///
/// Elementwise reciprocal operation. For integer operation, a TABLE should be
/// used with the appropriate ranges.
#[mlir::op(
    "tosa.reciprocal",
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
pub struct ReciprocalOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    pub input1_ty: Type<'a>,
    pub output: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept reciprocal_accept_0 {
            input: r#"func.func @test_reciprocal(%arg0: tensor<13x21x3xf32>) -> tensor<13x21x3xf32> {
  %0 = tosa.reciprocal %arg0 : (tensor<13x21x3xf32>) -> tensor<13x21x3xf32>
  return %0 : tensor<13x21x3xf32>
}
"#,
            custom: r#"module {
  func.func @test_reciprocal(%arg0: tensor<13x21x3xf32>) -> tensor<13x21x3xf32> {
    %0 = tosa.reciprocal %arg0 : (tensor<13x21x3xf32>) -> tensor<13x21x3xf32>
    return %0 : tensor<13x21x3xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<13x21x3xf32>) -> tensor<13x21x3xf32>, sym_name = "test_reciprocal"}> ({
  ^bb0(%arg0: tensor<13x21x3xf32>):
    %0 = "tosa.reciprocal"(%arg0) : (tensor<13x21x3xf32>) -> tensor<13x21x3xf32>
    "func.return"(%0) : (tensor<13x21x3xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept reciprocal_accept_1 {
            input: r#"func.func @reciprocal_fp(%arg0: tensor<38x47x44xf32>) -> tensor<38x47x44xf32> {
  %res = tosa.reciprocal %arg0  : (tensor<38x47x44xf32>) -> tensor<38x47x44xf32>
  return %res : tensor<38x47x44xf32>
}
"#,
            custom: r#"module {
  func.func @reciprocal_fp(%arg0: tensor<38x47x44xf32>) -> tensor<38x47x44xf32> {
    %0 = tosa.reciprocal %arg0 : (tensor<38x47x44xf32>) -> tensor<38x47x44xf32>
    return %0 : tensor<38x47x44xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<38x47x44xf32>) -> tensor<38x47x44xf32>, sym_name = "reciprocal_fp"}> ({
  ^bb0(%arg0: tensor<38x47x44xf32>):
    %0 = "tosa.reciprocal"(%arg0) : (tensor<38x47x44xf32>) -> tensor<38x47x44xf32>
    "func.return"(%0) : (tensor<38x47x44xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept reciprocal_accept_2 {
            input: r#"func.func @reciprocal_nofold_unranked_result() -> tensor<*xf32> {
  %input = "tosa.const"() {values = dense<2.0> : tensor<6x7xf32>} : () -> tensor<6x7xf32>
  %1 = tosa.reciprocal %input : (tensor<6x7xf32>) -> tensor<*xf32>
  return %1 : tensor<*xf32>
}
"#,
            custom: r#"module {
  func.func @reciprocal_nofold_unranked_result() -> tensor<*xf32> {
    %0 = "tosa.const"() <{values = dense<2.000000e+00> : tensor<6x7xf32>}> : () -> tensor<6x7xf32>
    %1 = tosa.reciprocal %0 : (tensor<6x7xf32>) -> tensor<*xf32>
    return %1 : tensor<*xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> tensor<*xf32>, sym_name = "reciprocal_nofold_unranked_result"}> ({
    %0 = "tosa.const"() <{values = dense<2.000000e+00> : tensor<6x7xf32>}> : () -> tensor<6x7xf32>
    %1 = "tosa.reciprocal"(%0) : (tensor<6x7xf32>) -> tensor<*xf32>
    "func.return"(%1) : (tensor<*xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
