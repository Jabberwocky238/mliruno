#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.logical_or`: Returns the truth value of x OR y element-wise.
///
/// Elementwise logical OR of input1 and input2. Axis of size 1 will be
/// broadcast as necessary. Rank of input tensors must match.
#[mlir::op(
    "tosa.logical_or",
    format = "$input1 `,` $input2 attr-dict `:` functional-type($input1 $input2, $output)",
    results(output),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        IsCommutative,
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
            ]),
            Tp::Elem(&Tp::Int(
                Some(1),
                Some(Sign::Signless)
            ))
        ]),
        "input2" = Tp::And(&[
            Tp::Tensor,
            Tp::Or(&[
                Tp::And(&[
                    Tp::RankedTensor,
                    Tp::DimsNonZero
                ]),
                Tp::UnrankedTensor
            ]),
            Tp::Elem(&Tp::Int(
                Some(1),
                Some(Sign::Signless)
            ))
        ]),
        "output" = Tp::And(&[
            Tp::Tensor,
            Tp::Or(&[
                Tp::And(&[
                    Tp::RankedTensor,
                    Tp::DimsNonZero
                ]),
                Tp::UnrankedTensor
            ]),
            Tp::Elem(&Tp::Int(
                Some(1),
                Some(Sign::Signless)
            ))
        ])
    )
)]
pub struct LogicalOrOp<'a> {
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
        accept logical_or_accept_0 {
            input: r#"func.func @test_logical_or(%arg0: tensor<13x1x3xi1>, %arg1: tensor<13x21x3xi1>) -> tensor<13x21x3xi1> {
  %0 = tosa.logical_or %arg0, %arg1 : (tensor<13x1x3xi1>, tensor<13x21x3xi1>) -> tensor<13x21x3xi1>
  return %0 : tensor<13x21x3xi1>
}
"#,
            custom: r#"module {
  func.func @test_logical_or(%arg0: tensor<13x1x3xi1>, %arg1: tensor<13x21x3xi1>) -> tensor<13x21x3xi1> {
    %0 = tosa.logical_or %arg0, %arg1 : (tensor<13x1x3xi1>, tensor<13x21x3xi1>) -> tensor<13x21x3xi1>
    return %0 : tensor<13x21x3xi1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<13x1x3xi1>, tensor<13x21x3xi1>) -> tensor<13x21x3xi1>, sym_name = "test_logical_or"}> ({
  ^bb0(%arg0: tensor<13x1x3xi1>, %arg1: tensor<13x21x3xi1>):
    %0 = "tosa.logical_or"(%arg0, %arg1) : (tensor<13x1x3xi1>, tensor<13x21x3xi1>) -> tensor<13x21x3xi1>
    "func.return"(%0) : (tensor<13x21x3xi1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept logical_or_accept_1 {
            input: r#"func.func @logicalor_any(%arg0: tensor<3x6x12x5xi1>, %arg1: tensor<3x6x1x5xi1>) -> tensor<3x6x12x5xi1> {
  %res = tosa.logical_or %arg0, %arg1  : (tensor<3x6x12x5xi1>, tensor<3x6x1x5xi1>) -> tensor<3x6x12x5xi1>
  return %res : tensor<3x6x12x5xi1>
}
"#,
            custom: r#"module {
  func.func @logicalor_any(%arg0: tensor<3x6x12x5xi1>, %arg1: tensor<3x6x1x5xi1>) -> tensor<3x6x12x5xi1> {
    %0 = tosa.logical_or %arg0, %arg1 : (tensor<3x6x12x5xi1>, tensor<3x6x1x5xi1>) -> tensor<3x6x12x5xi1>
    return %0 : tensor<3x6x12x5xi1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<3x6x12x5xi1>, tensor<3x6x1x5xi1>) -> tensor<3x6x12x5xi1>, sym_name = "logicalor_any"}> ({
  ^bb0(%arg0: tensor<3x6x12x5xi1>, %arg1: tensor<3x6x1x5xi1>):
    %0 = "tosa.logical_or"(%arg0, %arg1) : (tensor<3x6x12x5xi1>, tensor<3x6x1x5xi1>) -> tensor<3x6x12x5xi1>
    "func.return"(%0) : (tensor<3x6x12x5xi1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
