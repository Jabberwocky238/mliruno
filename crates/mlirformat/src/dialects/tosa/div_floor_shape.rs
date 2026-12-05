#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.div_floor_shape`: Elementwise floor divide of shapes.
///
/// Elementwise integer divide of input1 by input2. The result of the divide is rounded down.
#[mlir::op(
    "tosa.div_floor_shape",
    verifier,
    format = "$input1 `,` $input2 attr-dict `:` functional-type($input1 $input2, $output)",
    results(output),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        TosaOp,
        TosaResolvableShapeOperands,
        TosaShapeOperator,
        TosaShapeOperatorWithSameRanks
    ),
    effects(),
    types(
        "input1" = Tp::Dialect("tosa.shape"),
        "input2" = Tp::Dialect("tosa.shape"),
        "output" = Tp::Dialect("tosa.shape")
    )
)]
pub struct DivFloorShapeOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(input2_ty)]
    pub input2: ValueId,
    #[dtype(strip = "tosa.shape")]
    pub input1_ty: Type<'a>,
    #[dtype(strip = "tosa.shape")]
    pub input2_ty: Type<'a>,
    #[dtype(strip = "tosa.shape")]
    pub output: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for DivFloorShapeOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            super::Rules::same_shape_ranks(ssa, op)?;
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept div_floor_shape_accept_0 {
            input: r#"func.func @test_div_floor_shape() -> !tosa.shape<4> {
  %a = tosa.const_shape {values = dense<[5, 7, 10, 1]> : tensor<4xindex>} : () -> !tosa.shape<4>
  %b = tosa.const_shape {values = dense<[2, 3, 4, 3]> : tensor<4xindex>} : () -> !tosa.shape<4>
  %c = tosa.div_floor_shape %a, %b : (!tosa.shape<4>, !tosa.shape<4>) -> !tosa.shape<4>
  return %c : !tosa.shape<4>
}
"#,
            custom: r#"module {
  func.func @test_div_floor_shape() -> !tosa.shape<4> {
    %0 = tosa.const_shape  {values = dense<[5, 7, 10, 1]> : tensor<4xindex>} : () -> !tosa.shape<4>
    %1 = tosa.const_shape  {values = dense<[2, 3, 4, 3]> : tensor<4xindex>} : () -> !tosa.shape<4>
    %2 = tosa.div_floor_shape %0, %1 : (!tosa.shape<4>, !tosa.shape<4>) -> !tosa.shape<4>
    return %2 : !tosa.shape<4>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> !tosa.shape<4>, sym_name = "test_div_floor_shape"}> ({
    %0 = "tosa.const_shape"() <{values = dense<[5, 7, 10, 1]> : tensor<4xindex>}> : () -> !tosa.shape<4>
    %1 = "tosa.const_shape"() <{values = dense<[2, 3, 4, 3]> : tensor<4xindex>}> : () -> !tosa.shape<4>
    %2 = "tosa.div_floor_shape"(%0, %1) : (!tosa.shape<4>, !tosa.shape<4>) -> !tosa.shape<4>
    "func.return"(%2) : (!tosa.shape<4>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept div_floor_shape_accept_1 {
            input: r#"func.func @test_fold_div_floor_shape() -> !tosa.shape<6> {
  %a = tosa.const_shape {values = dense<[2, 7, 11, 22, 47, 46]> : tensor<6xindex>} : () -> !tosa.shape<6>
  %b = tosa.const_shape {values = dense<[1, 2, 2, 3, 5, 4]> : tensor<6xindex>} : () -> !tosa.shape<6>
  %c = tosa.div_floor_shape %a, %b : (!tosa.shape<6>, !tosa.shape<6>) -> !tosa.shape<6>
  return %c : !tosa.shape<6>
}
"#,
            custom: r#"module {
  func.func @test_fold_div_floor_shape() -> !tosa.shape<6> {
    %0 = tosa.const_shape  {values = dense<[2, 7, 11, 22, 47, 46]> : tensor<6xindex>} : () -> !tosa.shape<6>
    %1 = tosa.const_shape  {values = dense<[1, 2, 2, 3, 5, 4]> : tensor<6xindex>} : () -> !tosa.shape<6>
    %2 = tosa.div_floor_shape %0, %1 : (!tosa.shape<6>, !tosa.shape<6>) -> !tosa.shape<6>
    return %2 : !tosa.shape<6>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> !tosa.shape<6>, sym_name = "test_fold_div_floor_shape"}> ({
    %0 = "tosa.const_shape"() <{values = dense<[2, 7, 11, 22, 47, 46]> : tensor<6xindex>}> : () -> !tosa.shape<6>
    %1 = "tosa.const_shape"() <{values = dense<[1, 2, 2, 3, 5, 4]> : tensor<6xindex>}> : () -> !tosa.shape<6>
    %2 = "tosa.div_floor_shape"(%0, %1) : (!tosa.shape<6>, !tosa.shape<6>) -> !tosa.shape<6>
    "func.return"(%2) : (!tosa.shape<6>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept div_floor_shape_accept_2 {
            input: r#"func.func @test_no_fold_div_floor_shape_negative_input() -> !tosa.shape<6> {
  %a = tosa.const_shape {values = dense<[2, 7, 11, 22, 47, -7]> : tensor<6xindex>} : () -> !tosa.shape<6>
  %b = tosa.const_shape {values = dense<[1, 2, 2, 3, 5, 2]> : tensor<6xindex>} : () -> !tosa.shape<6>
  %c = tosa.div_floor_shape %a, %b : (!tosa.shape<6>, !tosa.shape<6>) -> !tosa.shape<6>
  return %c : !tosa.shape<6>
}
"#,
            custom: r#"module {
  func.func @test_no_fold_div_floor_shape_negative_input() -> !tosa.shape<6> {
    %0 = tosa.const_shape  {values = dense<[2, 7, 11, 22, 47, -7]> : tensor<6xindex>} : () -> !tosa.shape<6>
    %1 = tosa.const_shape  {values = dense<[1, 2, 2, 3, 5, 2]> : tensor<6xindex>} : () -> !tosa.shape<6>
    %2 = tosa.div_floor_shape %0, %1 : (!tosa.shape<6>, !tosa.shape<6>) -> !tosa.shape<6>
    return %2 : !tosa.shape<6>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> !tosa.shape<6>, sym_name = "test_no_fold_div_floor_shape_negative_input"}> ({
    %0 = "tosa.const_shape"() <{values = dense<[2, 7, 11, 22, 47, -7]> : tensor<6xindex>}> : () -> !tosa.shape<6>
    %1 = "tosa.const_shape"() <{values = dense<[1, 2, 2, 3, 5, 2]> : tensor<6xindex>}> : () -> !tosa.shape<6>
    %2 = "tosa.div_floor_shape"(%0, %1) : (!tosa.shape<6>, !tosa.shape<6>) -> !tosa.shape<6>
    "func.return"(%2) : (!tosa.shape<6>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify div_floor_shape_reject_verify_3 {
            input: r#"func.func @test_elementwise_shape_op_same_input_output_rank(%arg0: !tosa.shape<4>, %arg1: !tosa.shape<4>) -> !tosa.shape<3> {
  %0 = tosa.div_floor_shape %arg0, %arg1 : (!tosa.shape<4>, !tosa.shape<4>) -> !tosa.shape<3>
  return %0 : !tosa.shape<3>
}
"#,
            error: r#"'tosa.div_floor_shape' op result shape has different rank than operands"#,
        }
    }
}
