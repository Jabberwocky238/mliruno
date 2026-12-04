#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.cast`: Cast operation.
///
/// Casts a tensor from one data type to another.
#[mlir::op(
    "tosa.cast",
    format = "$input attr-dict `:` functional-type($input, $output)",
    results(output),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameOperandsAndResultShape,
        TosaOp,
        TosaResolvableShapeOperands
    ),
    effects(),
    kinds(
        operands = [K::Tensor],
        results = [K::Tensor]
    ),
    types(
        "input" = Tp::And(&[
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
pub struct CastOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub input_ty: Type<'a>,
    pub output: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cast_accept_0 {
            input: r#"func.func @cast_fold(%arg0: tensor<?x1xf32>) -> tensor<?x1xf32> {
  %0 = tosa.cast %arg0 : (tensor<?x1xf32>) -> tensor<?x1xf32>
  return %0 : tensor<?x1xf32>
}
"#,
            custom: r#"module {
  func.func @cast_fold(%arg0: tensor<?x1xf32>) -> tensor<?x1xf32> {
    %0 = tosa.cast %arg0 : (tensor<?x1xf32>) -> tensor<?x1xf32>
    return %0 : tensor<?x1xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x1xf32>) -> tensor<?x1xf32>, sym_name = "cast_fold"}> ({
  ^bb0(%arg0: tensor<?x1xf32>):
    %0 = "tosa.cast"(%arg0) : (tensor<?x1xf32>) -> tensor<?x1xf32>
    "func.return"(%0) : (tensor<?x1xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cast_accept_1 {
            input: r#"func.func @cast_int(%arg0: tensor<2x3xi8>) -> tensor<2x3xi32> {
  %res = tosa.cast %arg0 : (tensor<2x3xi8>) -> tensor<2x3xi32>
  return %res : tensor<2x3xi32>
}
"#,
            custom: r#"module {
  func.func @cast_int(%arg0: tensor<2x3xi8>) -> tensor<2x3xi32> {
    %0 = tosa.cast %arg0 : (tensor<2x3xi8>) -> tensor<2x3xi32>
    return %0 : tensor<2x3xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<2x3xi8>) -> tensor<2x3xi32>, sym_name = "cast_int"}> ({
  ^bb0(%arg0: tensor<2x3xi8>):
    %0 = "tosa.cast"(%arg0) : (tensor<2x3xi8>) -> tensor<2x3xi32>
    "func.return"(%0) : (tensor<2x3xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cast_accept_2 {
            input: r#"func.func @cast_nofold(%arg0: tensor<?x1xf32>) -> tensor<?x1xi32> {
  %0 = tosa.cast %arg0 : (tensor<?x1xf32>) -> tensor<?x1xi32>
  return %0 : tensor<?x1xi32>
}
"#,
            custom: r#"module {
  func.func @cast_nofold(%arg0: tensor<?x1xf32>) -> tensor<?x1xi32> {
    %0 = tosa.cast %arg0 : (tensor<?x1xf32>) -> tensor<?x1xi32>
    return %0 : tensor<?x1xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x1xf32>) -> tensor<?x1xi32>, sym_name = "cast_nofold"}> ({
  ^bb0(%arg0: tensor<?x1xf32>):
    %0 = "tosa.cast"(%arg0) : (tensor<?x1xf32>) -> tensor<?x1xi32>
    "func.return"(%0) : (tensor<?x1xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify cast_reject_verify_3 {
            input: r#"func.func @test_block_scaled_cast_scalar(%arg0: tensor<!tosa.block_scaled<BLOCK_SHAPE_32:f8E8M0FNU:f8E4M3FN>>) -> tensor<f32> {
  %0 = tosa.cast %arg0 : (tensor<!tosa.block_scaled<BLOCK_SHAPE_32:f8E8M0FNU:f8E4M3FN>>) -> tensor<f32>
  return %0 : tensor<f32>
}
"#,
            error: r#"'tosa.cast' op operand #0 must be tosa-conformant tensor of number values, but got 'tensor<!tosa.block_scaled<BLOCK_SHAPE_32:f8E8M0FNU:f8E4M3FN>>'"#,
        }
        reject_verify cast_reject_verify_4 {
            input: r#"func.func @test_cast_block_scaled_i32(%arg0: tensor<4x32x!tosa.block_scaled<BLOCK_SHAPE_32:f8E8M0FNU:f4E2M1FN>>) -> tensor<4x32xi32> {
  %0 = tosa.cast %arg0 : (tensor<4x32x!tosa.block_scaled<BLOCK_SHAPE_32:f8E8M0FNU:f4E2M1FN>>) -> tensor<4x32xi32>
  return %0 : tensor<4x32xi32>
}
"#,
            error: r#"'tosa.cast' op requires non-block-scaled element type to be floating-point when casting to or from block scaled element type, got 'i32'"#,
        }
    }
}
