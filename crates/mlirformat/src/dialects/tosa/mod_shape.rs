#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.mod_shape`: Elementwise modulo of shapes.
///
/// Elementwise modulo of input1 divided by input2.
#[mlir::op(
    "tosa.mod_shape",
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
pub struct ModShapeOp<'a> {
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

impl<'a> crate::VerifyOp<'a> for ModShapeOp<'a> {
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
        accept mod_shape_accept_0 {
            input: r#"func.func @test_mod_shape() {
  %a = tosa.const_shape {values = dense<[10, 11, 12]> : tensor<3xindex>} : () -> !tosa.shape<3>
  %b = tosa.const_shape {values = dense<[3, 5, 2]> : tensor<3xindex>} : () -> !tosa.shape<3>
  %c = tosa.mod_shape %a, %b : (!tosa.shape<3>, !tosa.shape<3>) -> !tosa.shape<3>
  return
}
"#,
            custom: r#"module {
  func.func @test_mod_shape() {
    %0 = tosa.const_shape  {values = dense<[10, 11, 12]> : tensor<3xindex>} : () -> !tosa.shape<3>
    %1 = tosa.const_shape  {values = dense<[3, 5, 2]> : tensor<3xindex>} : () -> !tosa.shape<3>
    %2 = tosa.mod_shape %0, %1 : (!tosa.shape<3>, !tosa.shape<3>) -> !tosa.shape<3>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "test_mod_shape"}> ({
    %0 = "tosa.const_shape"() <{values = dense<[10, 11, 12]> : tensor<3xindex>}> : () -> !tosa.shape<3>
    %1 = "tosa.const_shape"() <{values = dense<[3, 5, 2]> : tensor<3xindex>}> : () -> !tosa.shape<3>
    %2 = "tosa.mod_shape"(%0, %1) : (!tosa.shape<3>, !tosa.shape<3>) -> !tosa.shape<3>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mod_shape_accept_1 {
            input: r#"func.func @test_mod_shape() -> !tosa.shape<4> {
  %a = tosa.const_shape {values = dense<[9, 12, 10, 5]> : tensor<4xindex>} : () -> !tosa.shape<4>
  %b = tosa.const_shape {values = dense<[2, 5, 3, 4]> : tensor<4xindex>} : () -> !tosa.shape<4>
  %c = tosa.mod_shape %a, %b : (!tosa.shape<4>, !tosa.shape<4>) -> !tosa.shape<4>
  return %c : !tosa.shape<4>
}
"#,
            custom: r#"module {
  func.func @test_mod_shape() -> !tosa.shape<4> {
    %0 = tosa.const_shape  {values = dense<[9, 12, 10, 5]> : tensor<4xindex>} : () -> !tosa.shape<4>
    %1 = tosa.const_shape  {values = dense<[2, 5, 3, 4]> : tensor<4xindex>} : () -> !tosa.shape<4>
    %2 = tosa.mod_shape %0, %1 : (!tosa.shape<4>, !tosa.shape<4>) -> !tosa.shape<4>
    return %2 : !tosa.shape<4>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> !tosa.shape<4>, sym_name = "test_mod_shape"}> ({
    %0 = "tosa.const_shape"() <{values = dense<[9, 12, 10, 5]> : tensor<4xindex>}> : () -> !tosa.shape<4>
    %1 = "tosa.const_shape"() <{values = dense<[2, 5, 3, 4]> : tensor<4xindex>}> : () -> !tosa.shape<4>
    %2 = "tosa.mod_shape"(%0, %1) : (!tosa.shape<4>, !tosa.shape<4>) -> !tosa.shape<4>
    "func.return"(%2) : (!tosa.shape<4>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mod_shape_accept_2 {
            input: r#"func.func @test_fold_mod_shape() -> !tosa.shape<6> {
  %a = tosa.const_shape {values = dense<[24, 7, 65, 33, 39, 39]> : tensor<6xindex>} : () -> !tosa.shape<6>
  %b = tosa.const_shape {values = dense<[11, 2, 12, 13, 15, 14]> : tensor<6xindex>} : () -> !tosa.shape<6>
  %c = tosa.mod_shape %a, %b : (!tosa.shape<6>, !tosa.shape<6>) -> !tosa.shape<6>
  return %c : !tosa.shape<6>
}
"#,
            custom: r#"module {
  func.func @test_fold_mod_shape() -> !tosa.shape<6> {
    %0 = tosa.const_shape  {values = dense<[24, 7, 65, 33, 39, 39]> : tensor<6xindex>} : () -> !tosa.shape<6>
    %1 = tosa.const_shape  {values = dense<[11, 2, 12, 13, 15, 14]> : tensor<6xindex>} : () -> !tosa.shape<6>
    %2 = tosa.mod_shape %0, %1 : (!tosa.shape<6>, !tosa.shape<6>) -> !tosa.shape<6>
    return %2 : !tosa.shape<6>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> !tosa.shape<6>, sym_name = "test_fold_mod_shape"}> ({
    %0 = "tosa.const_shape"() <{values = dense<[24, 7, 65, 33, 39, 39]> : tensor<6xindex>}> : () -> !tosa.shape<6>
    %1 = "tosa.const_shape"() <{values = dense<[11, 2, 12, 13, 15, 14]> : tensor<6xindex>}> : () -> !tosa.shape<6>
    %2 = "tosa.mod_shape"(%0, %1) : (!tosa.shape<6>, !tosa.shape<6>) -> !tosa.shape<6>
    "func.return"(%2) : (!tosa.shape<6>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify mod_shape_reject_verify_3 {
            input: r#"func.func @test_mod_shape_input1_input2_rank_mismatch() -> !tosa.shape<6> {
  %a = tosa.const_shape {values = dense<[1, 2, 3, 4, 5, 6]> : tensor<6xindex>} : () -> !tosa.shape<6>
  %b = tosa.const_shape {values = dense<[1, 2, 3, 4, 5]> : tensor<5xindex>} : () -> !tosa.shape<5>
  %c = tosa.mod_shape %a, %b : (!tosa.shape<6>, !tosa.shape<5>) -> !tosa.shape<6>
  return %c : !tosa.shape<6>
}
"#,
            error: r#"'tosa.mod_shape' op operands don't have matching ranks"#,
        }
    }
}
