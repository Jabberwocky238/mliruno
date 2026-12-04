#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.bitwise_not`: Bitwise NOT operator.
///
/// Elementwise bitwise NOT of input tensor.
#[mlir::op(
    "tosa.bitwise_not",
    format = "$input1 attr-dict `:` functional-type($input1, $output)",
    results(output),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        ResultsBroadcastableShape,
        SameOperandsAndResultElementType,
        SameOperandsAndResultRank,
        SameOperandsAndResultShape,
        TosaElementwiseOperator,
        TosaOp,
        TosaResolvableShapeOperands
    ),
    effects(),
    kinds(
        operands = [K::Tensor],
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
pub struct BitwiseNotOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    pub input1_ty: Type<'a>,
    pub output: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept bitwise_not_accept_0 {
            input: r#"func.func @test_bitwise_not(%arg0: tensor<13x21x1xi32>) -> tensor<13x21x1xi32> {
  %0 = tosa.bitwise_not %arg0 : (tensor<13x21x1xi32>) -> tensor<13x21x1xi32>
  return %0 : tensor<13x21x1xi32>
}
"#,
            custom: r#"module {
  func.func @test_bitwise_not(%arg0: tensor<13x21x1xi32>) -> tensor<13x21x1xi32> {
    %0 = tosa.bitwise_not %arg0 : (tensor<13x21x1xi32>) -> tensor<13x21x1xi32>
    return %0 : tensor<13x21x1xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<13x21x1xi32>) -> tensor<13x21x1xi32>, sym_name = "test_bitwise_not"}> ({
  ^bb0(%arg0: tensor<13x21x1xi32>):
    %0 = "tosa.bitwise_not"(%arg0) : (tensor<13x21x1xi32>) -> tensor<13x21x1xi32>
    "func.return"(%0) : (tensor<13x21x1xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept bitwise_not_accept_1 {
            input: r#"func.func @bitwisenot_int(%arg0: tensor<12x56x50xi32>) -> tensor<12x56x50xi32> {
  %res = tosa.bitwise_not %arg0  : (tensor<12x56x50xi32>) -> tensor<12x56x50xi32>
  return %res : tensor<12x56x50xi32>
}
"#,
            custom: r#"module {
  func.func @bitwisenot_int(%arg0: tensor<12x56x50xi32>) -> tensor<12x56x50xi32> {
    %0 = tosa.bitwise_not %arg0 : (tensor<12x56x50xi32>) -> tensor<12x56x50xi32>
    return %0 : tensor<12x56x50xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<12x56x50xi32>) -> tensor<12x56x50xi32>, sym_name = "bitwisenot_int"}> ({
  ^bb0(%arg0: tensor<12x56x50xi32>):
    %0 = "tosa.bitwise_not"(%arg0) : (tensor<12x56x50xi32>) -> tensor<12x56x50xi32>
    "func.return"(%0) : (tensor<12x56x50xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept bitwise_not_accept_2 {
            input: r#"func.func @test_static_unary_path_to_const() -> tensor<1x2x3x4xi32> {
  %0 = "tosa.const"() {values = dense<1> : tensor<1x3x4x2xi32>} : () -> tensor<1x3x4x2xi32>
  %clamp = tosa.clamp %0 {max_val = 2147483647 : i32, min_val = 0 : i32} : (tensor<1x3x4x2xi32>) -> tensor<1x3x4x2xi32>
  %abs = tosa.abs %clamp : (tensor<1x3x4x2xi32>) -> tensor<1x3x4x2xi32>
  %bitwise_not = tosa.bitwise_not %abs : (tensor<1x3x4x2xi32>) -> tensor<1x3x4x2xi32>
  %1 = tosa.transpose %bitwise_not {perms = array<i32: 0, 3, 1, 2>}: (tensor<1x3x4x2xi32>) -> tensor<1x2x3x4xi32>
  return %1 : tensor<1x2x3x4xi32>
}
"#,
            custom: r#"module {
  func.func @test_static_unary_path_to_const() -> tensor<1x2x3x4xi32> {
    %0 = "tosa.const"() <{values = dense<1> : tensor<1x3x4x2xi32>}> : () -> tensor<1x3x4x2xi32>
    %1 = tosa.clamp %0 {max_val = 2147483647 : i32, min_val = 0 : i32} : (tensor<1x3x4x2xi32>) -> tensor<1x3x4x2xi32>
    %2 = tosa.abs %1 : (tensor<1x3x4x2xi32>) -> tensor<1x3x4x2xi32>
    %3 = tosa.bitwise_not %2 : (tensor<1x3x4x2xi32>) -> tensor<1x3x4x2xi32>
    %4 = tosa.transpose %3 {perms = array<i32: 0, 3, 1, 2>} : (tensor<1x3x4x2xi32>) -> tensor<1x2x3x4xi32>
    return %4 : tensor<1x2x3x4xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> tensor<1x2x3x4xi32>, sym_name = "test_static_unary_path_to_const"}> ({
    %0 = "tosa.const"() <{values = dense<1> : tensor<1x3x4x2xi32>}> : () -> tensor<1x3x4x2xi32>
    %1 = "tosa.clamp"(%0) <{max_val = 2147483647 : i32, min_val = 0 : i32, nan_mode = #tosa.nan_mode<PROPAGATE>}> : (tensor<1x3x4x2xi32>) -> tensor<1x3x4x2xi32>
    %2 = "tosa.abs"(%1) : (tensor<1x3x4x2xi32>) -> tensor<1x3x4x2xi32>
    %3 = "tosa.bitwise_not"(%2) : (tensor<1x3x4x2xi32>) -> tensor<1x3x4x2xi32>
    %4 = "tosa.transpose"(%3) <{perms = array<i32: 0, 3, 1, 2>}> : (tensor<1x3x4x2xi32>) -> tensor<1x2x3x4xi32>
    "func.return"(%4) : (tensor<1x2x3x4xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
