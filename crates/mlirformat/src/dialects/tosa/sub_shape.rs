#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.sub_shape`: Elementwise subtraction of shapes.
///
/// Elementwise subtraction of input1 and input2. Size of shapes must match.
#[mlir::op(
    "tosa.sub_shape",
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
pub struct SubShapeOp<'a> {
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

impl<'a> crate::VerifyOp<'a> for SubShapeOp<'a> {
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
        accept sub_shape_accept_0 {
            input: r#"func.func @test_sub_shape() -> !tosa.shape<3> {
  %a = tosa.const_shape {values = dense<[10, 5, 3]> : tensor<3xindex>} : () -> !tosa.shape<3>
  %b = tosa.const_shape {values = dense<[2, 1, 1]> : tensor<3xindex>} : () -> !tosa.shape<3>
  %c = tosa.sub_shape %a, %b : (!tosa.shape<3>, !tosa.shape<3>) -> !tosa.shape<3>
  return %c : !tosa.shape<3>
}
"#,
            custom: r#"module {
  func.func @test_sub_shape() -> !tosa.shape<3> {
    %0 = tosa.const_shape  {values = dense<[10, 5, 3]> : tensor<3xindex>} : () -> !tosa.shape<3>
    %1 = tosa.const_shape  {values = dense<[2, 1, 1]> : tensor<3xindex>} : () -> !tosa.shape<3>
    %2 = tosa.sub_shape %0, %1 : (!tosa.shape<3>, !tosa.shape<3>) -> !tosa.shape<3>
    return %2 : !tosa.shape<3>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> !tosa.shape<3>, sym_name = "test_sub_shape"}> ({
    %0 = "tosa.const_shape"() <{values = dense<[10, 5, 3]> : tensor<3xindex>}> : () -> !tosa.shape<3>
    %1 = "tosa.const_shape"() <{values = dense<[2, 1, 1]> : tensor<3xindex>}> : () -> !tosa.shape<3>
    %2 = "tosa.sub_shape"(%0, %1) : (!tosa.shape<3>, !tosa.shape<3>) -> !tosa.shape<3>
    "func.return"(%2) : (!tosa.shape<3>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sub_shape_accept_1 {
            input: r#"func.func @test_fold_sub_shape() -> !tosa.shape<6> {
  %a = tosa.const_shape {values = dense<[12, 22, 32, 42, 52, 62]> : tensor<6xindex>} : () -> !tosa.shape<6>
  %b = tosa.const_shape {values = dense<[10, 18, 26, 34, 42, 50]> : tensor<6xindex>} : () -> !tosa.shape<6>
  %c = tosa.sub_shape %a, %b : (!tosa.shape<6>, !tosa.shape<6>) -> !tosa.shape<6>
  return %c : !tosa.shape<6>
}
"#,
            custom: r#"module {
  func.func @test_fold_sub_shape() -> !tosa.shape<6> {
    %0 = tosa.const_shape  {values = dense<[12, 22, 32, 42, 52, 62]> : tensor<6xindex>} : () -> !tosa.shape<6>
    %1 = tosa.const_shape  {values = dense<[10, 18, 26, 34, 42, 50]> : tensor<6xindex>} : () -> !tosa.shape<6>
    %2 = tosa.sub_shape %0, %1 : (!tosa.shape<6>, !tosa.shape<6>) -> !tosa.shape<6>
    return %2 : !tosa.shape<6>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> !tosa.shape<6>, sym_name = "test_fold_sub_shape"}> ({
    %0 = "tosa.const_shape"() <{values = dense<[12, 22, 32, 42, 52, 62]> : tensor<6xindex>}> : () -> !tosa.shape<6>
    %1 = "tosa.const_shape"() <{values = dense<[10, 18, 26, 34, 42, 50]> : tensor<6xindex>}> : () -> !tosa.shape<6>
    %2 = "tosa.sub_shape"(%0, %1) : (!tosa.shape<6>, !tosa.shape<6>) -> !tosa.shape<6>
    "func.return"(%2) : (!tosa.shape<6>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sub_shape_accept_2 {
            input: r#"func.func @test_no_fold_sub_shape_positive_overflow() -> !tosa.shape<6> {
  %a = tosa.const_shape {values = dense<[1, 2, 3, 4, 5, 9223372036854775807]> : tensor<6xindex>} : () -> !tosa.shape<6>
  %b = tosa.const_shape {values = dense<[1, 2, 3, 4, 5, -1]> : tensor<6xindex>} : () -> !tosa.shape<6>
  %c = tosa.sub_shape %a, %b : (!tosa.shape<6>, !tosa.shape<6>) -> !tosa.shape<6>
  return %c : !tosa.shape<6>
}
"#,
            custom: r#"module {
  func.func @test_no_fold_sub_shape_positive_overflow() -> !tosa.shape<6> {
    %0 = tosa.const_shape  {values = dense<[1, 2, 3, 4, 5, 9223372036854775807]> : tensor<6xindex>} : () -> !tosa.shape<6>
    %1 = tosa.const_shape  {values = dense<[1, 2, 3, 4, 5, -1]> : tensor<6xindex>} : () -> !tosa.shape<6>
    %2 = tosa.sub_shape %0, %1 : (!tosa.shape<6>, !tosa.shape<6>) -> !tosa.shape<6>
    return %2 : !tosa.shape<6>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> !tosa.shape<6>, sym_name = "test_no_fold_sub_shape_positive_overflow"}> ({
    %0 = "tosa.const_shape"() <{values = dense<[1, 2, 3, 4, 5, 9223372036854775807]> : tensor<6xindex>}> : () -> !tosa.shape<6>
    %1 = "tosa.const_shape"() <{values = dense<[1, 2, 3, 4, 5, -1]> : tensor<6xindex>}> : () -> !tosa.shape<6>
    %2 = "tosa.sub_shape"(%0, %1) : (!tosa.shape<6>, !tosa.shape<6>) -> !tosa.shape<6>
    "func.return"(%2) : (!tosa.shape<6>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
