#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.equal`: Returns the truth value of (input1 == input2) element-wise.
///
/// Elementwise comparison operation.
#[mlir::op(
    "tosa.equal",
    format = "$input1 `,` $input2 attr-dict `:` functional-type($input1 $input2, $output)",
    results(output),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        IsCommutative,
        ResultsBroadcastableShape,
        SameOperandsAndResultRank,
        SameOperandsElementType,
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
            ]),
            Tp::Elem(&Tp::Int(
                Some(1),
                Some(Sign::Signless)
            ))
        ])
    )
)]
pub struct EqualOp<'a> {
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
        accept equal_accept_0 {
            input: r#"func.func @fold_eq_i32(%arg0 : tensor<10xi32>) -> (tensor<10xi1>) {
  %0 = tosa.equal %arg0, %arg0 : (tensor<10xi32>, tensor<10xi32>) -> tensor<10xi1>
  return %0 : tensor<10xi1>
}
"#,
            custom: r#"module {
  func.func @fold_eq_i32(%arg0: tensor<10xi32>) -> tensor<10xi1> {
    %0 = tosa.equal %arg0, %arg0 : (tensor<10xi32>, tensor<10xi32>) -> tensor<10xi1>
    return %0 : tensor<10xi1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<10xi32>) -> tensor<10xi1>, sym_name = "fold_eq_i32"}> ({
  ^bb0(%arg0: tensor<10xi32>):
    %0 = "tosa.equal"(%arg0, %arg0) : (tensor<10xi32>, tensor<10xi32>) -> tensor<10xi1>
    "func.return"(%0) : (tensor<10xi1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept equal_accept_1 {
            input: r#"func.func @try_fold_equal_with_unranked_tensor(%arg0: tensor<4xi32>, %arg1: tensor<1xi32>) {
  %0 = tosa.equal %arg0, %arg1 : (tensor<4xi32>, tensor<1xi32>) -> tensor<*xi1>
  return
}
"#,
            custom: r#"module {
  func.func @try_fold_equal_with_unranked_tensor(%arg0: tensor<4xi32>, %arg1: tensor<1xi32>) {
    %0 = tosa.equal %arg0, %arg1 : (tensor<4xi32>, tensor<1xi32>) -> tensor<*xi1>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<4xi32>, tensor<1xi32>) -> (), sym_name = "try_fold_equal_with_unranked_tensor"}> ({
  ^bb0(%arg0: tensor<4xi32>, %arg1: tensor<1xi32>):
    %0 = "tosa.equal"(%arg0, %arg1) : (tensor<4xi32>, tensor<1xi32>) -> tensor<*xi1>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept equal_accept_2 {
            input: r#"func.func @test_equal(%arg0: tensor<13x21x3xf32>, %arg1: tensor<13x1x3xf32>) -> tensor<13x21x3xi1> {
  %0 = tosa.equal %arg0, %arg1 : (tensor<13x21x3xf32>, tensor<13x1x3xf32>) -> tensor<13x21x3xi1>
  return %0 : tensor<13x21x3xi1>
}
"#,
            custom: r#"module {
  func.func @test_equal(%arg0: tensor<13x21x3xf32>, %arg1: tensor<13x1x3xf32>) -> tensor<13x21x3xi1> {
    %0 = tosa.equal %arg0, %arg1 : (tensor<13x21x3xf32>, tensor<13x1x3xf32>) -> tensor<13x21x3xi1>
    return %0 : tensor<13x21x3xi1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<13x21x3xf32>, tensor<13x1x3xf32>) -> tensor<13x21x3xi1>, sym_name = "test_equal"}> ({
  ^bb0(%arg0: tensor<13x21x3xf32>, %arg1: tensor<13x1x3xf32>):
    %0 = "tosa.equal"(%arg0, %arg1) : (tensor<13x21x3xf32>, tensor<13x1x3xf32>) -> tensor<13x21x3xi1>
    "func.return"(%0) : (tensor<13x21x3xi1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
