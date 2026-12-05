#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.assert_equal_shape`: Verify two shapes are equal.
///
/// Verify input1 and input2 are equal. If allow_broadcast is set, shapes which
/// are broadcast compatible are allowed.
#[mlir::op(
    "tosa.assert_equal_shape",
    verifier,
    format = "$input1 `,` $input2 attr-dict `:` functional-type($input1 $input2,)",
    traits(
        TosaOp,
        TosaResolvableShapeOperands,
        TosaShapeOperator,
        TosaShapeOperatorWithSameRanks
    ),
    ods("allow_broadcast" = C::Bool),
    types(
        "input1" = Tp::Dialect("tosa.shape"),
        "input2" = Tp::Dialect("tosa.shape")
    )
)]
pub struct AssertEqualShapeOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(input2_ty)]
    pub input2: ValueId,
    pub allow_broadcast: Attribute<'a>,
    #[dtype(strip = "tosa.shape")]
    pub input1_ty: Type<'a>,
    #[dtype(strip = "tosa.shape")]
    pub input2_ty: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for AssertEqualShapeOp<'a> {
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
        accept assert_equal_shape_accept_0 {
            input: r#"func.func @test_assert_equal_shape() {
  %0 = tosa.const_shape {values = dense<[10, 15]> : tensor<2xindex>} : () -> !tosa.shape<2>
  %1 = tosa.const_shape {values = dense<[5, 2]> : tensor<2xindex>} : () -> !tosa.shape<2>
  tosa.assert_equal_shape %0, %1 {allow_broadcast = true} : (!tosa.shape<2>, !tosa.shape<2>) -> ()
  return
}
"#,
            custom: r#"module {
  func.func @test_assert_equal_shape() {
    %0 = tosa.const_shape  {values = dense<[10, 15]> : tensor<2xindex>} : () -> !tosa.shape<2>
    %1 = tosa.const_shape  {values = dense<[5, 2]> : tensor<2xindex>} : () -> !tosa.shape<2>
    tosa.assert_equal_shape %0, %1 {allow_broadcast = true} : (!tosa.shape<2>, !tosa.shape<2>) -> ()
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "test_assert_equal_shape"}> ({
    %0 = "tosa.const_shape"() <{values = dense<[10, 15]> : tensor<2xindex>}> : () -> !tosa.shape<2>
    %1 = "tosa.const_shape"() <{values = dense<[5, 2]> : tensor<2xindex>}> : () -> !tosa.shape<2>
    "tosa.assert_equal_shape"(%0, %1) <{allow_broadcast = true}> : (!tosa.shape<2>, !tosa.shape<2>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify assert_equal_shape_reject_verify_1 {
            input: r#"func.func @test_missmatched_ranks() {
  %0 = tosa.const_shape {values = dense<[10]> : tensor<1xindex>} : () -> !tosa.shape<1>
  %1 = tosa.const_shape {values = dense<[10, 15]> : tensor<2xindex>} : () -> !tosa.shape<2>
  tosa.assert_equal_shape %0, %1 {allow_broadcast = true} : (!tosa.shape<1>, !tosa.shape<2>) -> ()
  return
}
"#,
            error: r#"'tosa.assert_equal_shape' op operands don't have matching ranks"#,
        }
    }
}
