#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.logical_right_shift`: Elementwise Logical Right Shift.
///
/// Elementwise logical right shift of input1 by the amount specified in input2.
/// Axis of size 1 will be broadcast, as necessary. Rank of input tensors must
/// match.
///
/// This operation is not pure. Undefined behaviour may occur if the specified
/// shift is out of range.
#[mlir::op(
    "tosa.logical_right_shift",
    format = "$input1 `,` $input2 attr-dict `:` functional-type($input1 $input2, $output)",
    results(output),
    traits(
        ResultsBroadcastableShape,
        SameOperandsAndResultElementType,
        SameOperandsAndResultRank,
        TosaElementwiseOperator,
        TosaOp,
        TosaResolvableShapeOperands
    ),
    effects(),
    kinds(
        operands = [
            K::Tensor,
            K::Tensor
        ],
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
        "input2" = Tp::And(&[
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
pub struct LogicalRightShiftOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(input2_ty)]
    pub input2: ValueId,
    pub input1_ty: Type<'a>,
    pub input2_ty: Type<'a>,
    pub output: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept logical_right_shift_accept_0 {
            input: r#"func.func @test_logical_right_shift(%arg0: tensor<13x21x3xi32>, %arg1: tensor<13x21x1xi32>) -> tensor<13x21x3xi32> {
  %0 = tosa.logical_right_shift %arg0, %arg1 : (tensor<13x21x3xi32>, tensor<13x21x1xi32>) -> tensor<13x21x3xi32>
  return %0 : tensor<13x21x3xi32>
}
"#,
            custom: r#"module {
  func.func @test_logical_right_shift(%arg0: tensor<13x21x3xi32>, %arg1: tensor<13x21x1xi32>) -> tensor<13x21x3xi32> {
    %0 = tosa.logical_right_shift %arg0, %arg1 : (tensor<13x21x3xi32>, tensor<13x21x1xi32>) -> tensor<13x21x3xi32>
    return %0 : tensor<13x21x3xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<13x21x3xi32>, tensor<13x21x1xi32>) -> tensor<13x21x3xi32>, sym_name = "test_logical_right_shift"}> ({
  ^bb0(%arg0: tensor<13x21x3xi32>, %arg1: tensor<13x21x1xi32>):
    %0 = "tosa.logical_right_shift"(%arg0, %arg1) : (tensor<13x21x3xi32>, tensor<13x21x1xi32>) -> tensor<13x21x3xi32>
    "func.return"(%0) : (tensor<13x21x3xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept logical_right_shift_accept_1 {
            input: r#"func.func @logicalrightshift_any(%arg0: tensor<6x13x1x19xi8>, %arg1: tensor<6x13x6x19xi8>) -> tensor<6x13x6x19xi8> {
  %res = tosa.logical_right_shift %arg0, %arg1  : (tensor<6x13x1x19xi8>, tensor<6x13x6x19xi8>) -> tensor<6x13x6x19xi8>
  return %res : tensor<6x13x6x19xi8>
}
"#,
            custom: r#"module {
  func.func @logicalrightshift_any(%arg0: tensor<6x13x1x19xi8>, %arg1: tensor<6x13x6x19xi8>) -> tensor<6x13x6x19xi8> {
    %0 = tosa.logical_right_shift %arg0, %arg1 : (tensor<6x13x1x19xi8>, tensor<6x13x6x19xi8>) -> tensor<6x13x6x19xi8>
    return %0 : tensor<6x13x6x19xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<6x13x1x19xi8>, tensor<6x13x6x19xi8>) -> tensor<6x13x6x19xi8>, sym_name = "logicalrightshift_any"}> ({
  ^bb0(%arg0: tensor<6x13x1x19xi8>, %arg1: tensor<6x13x6x19xi8>):
    %0 = "tosa.logical_right_shift"(%arg0, %arg1) : (tensor<6x13x1x19xi8>, tensor<6x13x6x19xi8>) -> tensor<6x13x6x19xi8>
    "func.return"(%0) : (tensor<6x13x6x19xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
