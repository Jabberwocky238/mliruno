#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.const`: Constant operator.
///
/// A node containing constant data for use as the input to an operation. May
/// hold data in any of the supported data formats.
///
/// Example:
///
/// ```mlir
/// // Generic form
/// %out = "tosa.const"() {values = dense<0> : tensor<2x3xi32>} : () -> tensor<2x3xi32>
/// ```
///
/// Generic form only (no assembly format).
#[mlir::op(
    "tosa.const",
    results(output),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        ConstantLike,
        TosaOp,
        TosaResolvableShapeOperands
    ),
    effects(),
    kinds(results = [K::Tensor]),
    types("output" = Tp::And(&[
        Tp::Tensor,
        Tp::Or(&[
            Tp::And(&[
                Tp::RankedTensor,
                Tp::DimsNonZero
            ]),
            Tp::UnrankedTensor
        ])
    ])),
    matches("all of {values, output} have same shape" = Same(
        What::Shape,
        &[
            "values",
            "output"
        ]
    ))
)]
pub struct ConstOp<'a> {
    pub values: Attribute<'a>,
    pub output: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept const_accept_0 {
            input: r#"func.func @const_test() -> (tensor<i32>) {
  %result = "tosa.const"() {values = dense<3> : tensor<i32>} : () -> tensor<i32>

  return %result : tensor<i32>
}
"#,
            custom: r#"module {
  func.func @const_test() -> tensor<i32> {
    %0 = "tosa.const"() <{values = dense<3> : tensor<i32>}> : () -> tensor<i32>
    return %0 : tensor<i32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> tensor<i32>, sym_name = "const_test"}> ({
    %0 = "tosa.const"() <{values = dense<3> : tensor<i32>}> : () -> tensor<i32>
    "func.return"(%0) : (tensor<i32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept const_accept_1 {
            input: r#"func.func @const_i4() -> tensor<2xi4> {
  %res = "tosa.const"() <{values = dense<[7, -8]> : tensor<2xi4>}> : () -> tensor<2xi4>
  return %res : tensor<2xi4>
}
"#,
            custom: r#"module {
  func.func @const_i4() -> tensor<2xi4> {
    %0 = "tosa.const"() <{values = dense<[7, -8]> : tensor<2xi4>}> : () -> tensor<2xi4>
    return %0 : tensor<2xi4>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> tensor<2xi4>, sym_name = "const_i4"}> ({
    %0 = "tosa.const"() <{values = dense<[7, -8]> : tensor<2xi4>}> : () -> tensor<2xi4>
    "func.return"(%0) : (tensor<2xi4>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept const_accept_2 {
            input: r#"func.func @test_const() -> tensor<2xi64> {
  %0 = "tosa.const"() <{values = dense<[1, 2]> : tensor<2xi64>}> : () -> tensor<2xi64>
  return %0 : tensor<2xi64>
}
"#,
            custom: r#"module {
  func.func @test_const() -> tensor<2xi64> {
    %0 = "tosa.const"() <{values = dense<[1, 2]> : tensor<2xi64>}> : () -> tensor<2xi64>
    return %0 : tensor<2xi64>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> tensor<2xi64>, sym_name = "test_const"}> ({
    %0 = "tosa.const"() <{values = dense<[1, 2]> : tensor<2xi64>}> : () -> tensor<2xi64>
    "func.return"(%0) : (tensor<2xi64>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify const_reject_verify_3 {
            input: r#"!mxint8 = !tosa.block_scaled<BLOCK_SHAPE_32:f8E8M0FNU:!tosa.mxint8>
!mxint8_scale = !tosa.block_scaled<BLOCK_SHAPE_32:f8E8M0FNU:!tosa.mxint8, {1.0, 2.0, 4.0}>

func.func @test_block_scaled_const_invalid_num_scales() -> tensor<2x32x!mxint8> {
  %0 = "tosa.const"() <{values = dense<tensor<2x32x!mxint8_scale> : 0 : i8>}> : () -> tensor<2x32x!mxint8>
  return %0 : tensor<2x32x!mxint8>
}
"#,
            error: r#"'tosa.const' op block scaled attribute type is not valid, got 'tensor<2x32x!tosa.block_scaled<BLOCK_SHAPE_32:f8E8M0FNU:!tosa.mxint8, {1.000000e+00, 2.000000e+00, 4.000000e+00}>>'"#,
        }
        reject_verify const_reject_verify_4 {
            input: r#"func.func @test_block_scaled_const_invalid_num_scales_wide_inner_dim() -> tensor<2x64x!tosa.block_scaled<BLOCK_SHAPE_32:f8E8M0FNU:!tosa.mxint8>> {
  %0 = "tosa.const"() <{values = dense<tensor<2x64x!tosa.block_scaled<BLOCK_SHAPE_32:f8E8M0FNU:!tosa.mxint8, {1.0, 2.0}>> : 0 : i8>}> : () -> tensor<2x64x!tosa.block_scaled<BLOCK_SHAPE_32:f8E8M0FNU:!tosa.mxint8>>
  return %0 : tensor<2x64x!tosa.block_scaled<BLOCK_SHAPE_32:f8E8M0FNU:!tosa.mxint8>>
}
"#,
            error: r#"'tosa.const' op block scaled attribute type is not valid, got 'tensor<2x64x!tosa.block_scaled<BLOCK_SHAPE_32:f8E8M0FNU:!tosa.mxint8, {1.000000e+00, 2.000000e+00}>>'"#,
        }
    }
}
