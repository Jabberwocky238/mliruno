#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.log2_floor_shape`: Elementwise floor base-2 logarithm of shapes.
///
/// Computation of the base two logarithm of each element in input. Result is rounded down.
#[mlir::op(
    "tosa.log2_floor_shape",
    verifier,
    format = "$input attr-dict `:` functional-type($input, $output)",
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
        "input" = Tp::Dialect("tosa.shape"),
        "output" = Tp::Dialect("tosa.shape")
    )
)]
pub struct Log2FloorShapeOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[dtype(strip = "tosa.shape")]
    pub input_ty: Type<'a>,
    #[dtype(strip = "tosa.shape")]
    pub output: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for Log2FloorShapeOp<'a> {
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
        accept log2_floor_shape_accept_0 {
            input: r#"func.func @test_log2_floor_shape() -> !tosa.shape<4> {
  %a = tosa.const_shape {values = dense<[5, 7, 10, 1]> : tensor<4xindex>} : () -> !tosa.shape<4>
  %b = tosa.log2_floor_shape %a : (!tosa.shape<4>) -> !tosa.shape<4>
  return %b : !tosa.shape<4>
}
"#,
            custom: r#"module {
  func.func @test_log2_floor_shape() -> !tosa.shape<4> {
    %0 = tosa.const_shape  {values = dense<[5, 7, 10, 1]> : tensor<4xindex>} : () -> !tosa.shape<4>
    %1 = tosa.log2_floor_shape %0 : (!tosa.shape<4>) -> !tosa.shape<4>
    return %1 : !tosa.shape<4>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> !tosa.shape<4>, sym_name = "test_log2_floor_shape"}> ({
    %0 = "tosa.const_shape"() <{values = dense<[5, 7, 10, 1]> : tensor<4xindex>}> : () -> !tosa.shape<4>
    %1 = "tosa.log2_floor_shape"(%0) : (!tosa.shape<4>) -> !tosa.shape<4>
    "func.return"(%1) : (!tosa.shape<4>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept log2_floor_shape_accept_1 {
            input: r#"func.func @test_log2_floor_shape() -> !tosa.shape<6> {
  %a = tosa.const_shape {values = dense<[4, 9, 14, 1, 7, 30]> : tensor<6xindex>} : () -> !tosa.shape<6>
  %c = tosa.log2_floor_shape %a : (!tosa.shape<6>) -> !tosa.shape<6>
  return %c : !tosa.shape<6>
}
"#,
            custom: r#"module {
  func.func @test_log2_floor_shape() -> !tosa.shape<6> {
    %0 = tosa.const_shape  {values = dense<[4, 9, 14, 1, 7, 30]> : tensor<6xindex>} : () -> !tosa.shape<6>
    %1 = tosa.log2_floor_shape %0 : (!tosa.shape<6>) -> !tosa.shape<6>
    return %1 : !tosa.shape<6>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> !tosa.shape<6>, sym_name = "test_log2_floor_shape"}> ({
    %0 = "tosa.const_shape"() <{values = dense<[4, 9, 14, 1, 7, 30]> : tensor<6xindex>}> : () -> !tosa.shape<6>
    %1 = "tosa.log2_floor_shape"(%0) : (!tosa.shape<6>) -> !tosa.shape<6>
    "func.return"(%1) : (!tosa.shape<6>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept log2_floor_shape_accept_2 {
            input: r#"func.func @test_log2_floor_shape_zero() -> !tosa.shape<6> {
  %a = tosa.const_shape {values = dense<[4, 9, 0, 1, 7, 30]> : tensor<6xindex>} : () -> !tosa.shape<6>
  %c = tosa.log2_floor_shape %a : (!tosa.shape<6>) -> !tosa.shape<6>
  return %c : !tosa.shape<6>
}
"#,
            custom: r#"module {
  func.func @test_log2_floor_shape_zero() -> !tosa.shape<6> {
    %0 = tosa.const_shape  {values = dense<[4, 9, 0, 1, 7, 30]> : tensor<6xindex>} : () -> !tosa.shape<6>
    %1 = tosa.log2_floor_shape %0 : (!tosa.shape<6>) -> !tosa.shape<6>
    return %1 : !tosa.shape<6>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> !tosa.shape<6>, sym_name = "test_log2_floor_shape_zero"}> ({
    %0 = "tosa.const_shape"() <{values = dense<[4, 9, 0, 1, 7, 30]> : tensor<6xindex>}> : () -> !tosa.shape<6>
    %1 = "tosa.log2_floor_shape"(%0) : (!tosa.shape<6>) -> !tosa.shape<6>
    "func.return"(%1) : (!tosa.shape<6>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
