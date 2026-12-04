#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// The tosa ops of the custom form of TOSA's C++: operands, the attributes (properties among
// them, an enum by its case alone) and the functional type; `tosa.cond_if` and
// `tosa.while_loop` with their regions


// ---- from tosa.gen.rs ----

/// `tosa.abs`: Elementwise abs operator.
///
/// Elementwise absolute value operation.
///
/// This operation is not pure. Undefined behaviour may occur if the
/// calculated result underflows.
///
/// Example:
///
/// ```mlir
/// %output = tosa.abs(%input1) : (tensor<21x3xf32>) -> tensor<21x3xf32>
/// ```
#[mlir::op(
    "tosa.abs",
    format = "$input1 attr-dict `:` functional-type($input1, $output)",
    results(output),
    traits(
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
pub struct AbsOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    pub input1_ty: Type<'a>,
    pub output: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept abs_accept_0 {
            input: r#"func.func @simple_abs(%arg0: tensor<2x3xf32>) -> tensor<2x3xf32> {
  %0 = tosa.abs %arg0 : (tensor<2x3xf32>) -> tensor<2x3xf32>
  return %0 : tensor<2x3xf32>
}
"#,
            custom: r#"module {
  func.func @simple_abs(%arg0: tensor<2x3xf32>) -> tensor<2x3xf32> {
    %0 = tosa.abs %arg0 : (tensor<2x3xf32>) -> tensor<2x3xf32>
    return %0 : tensor<2x3xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<2x3xf32>) -> tensor<2x3xf32>, sym_name = "simple_abs"}> ({
  ^bb0(%arg0: tensor<2x3xf32>):
    %0 = "tosa.abs"(%arg0) : (tensor<2x3xf32>) -> tensor<2x3xf32>
    "func.return"(%0) : (tensor<2x3xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept abs_accept_1 {
            input: r#"func.func @test_abs(%arg0: tensor<13x21x3xf32>) -> tensor<13x21x3xf32> {
  %0 = tosa.abs %arg0 : (tensor<13x21x3xf32>) -> tensor<13x21x3xf32>
  return %0 : tensor<13x21x3xf32>
}
"#,
            custom: r#"module {
  func.func @test_abs(%arg0: tensor<13x21x3xf32>) -> tensor<13x21x3xf32> {
    %0 = tosa.abs %arg0 : (tensor<13x21x3xf32>) -> tensor<13x21x3xf32>
    return %0 : tensor<13x21x3xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<13x21x3xf32>) -> tensor<13x21x3xf32>, sym_name = "test_abs"}> ({
  ^bb0(%arg0: tensor<13x21x3xf32>):
    %0 = "tosa.abs"(%arg0) : (tensor<13x21x3xf32>) -> tensor<13x21x3xf32>
    "func.return"(%0) : (tensor<13x21x3xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept abs_accept_2 {
            input: r#"func.func @abs_int(%arg0: tensor<5x1x4x4xi32>) -> tensor<5x1x4x4xi32> {
  %res = tosa.abs %arg0  : (tensor<5x1x4x4xi32>) -> tensor<5x1x4x4xi32>
  return %res : tensor<5x1x4x4xi32>
}
"#,
            custom: r#"module {
  func.func @abs_int(%arg0: tensor<5x1x4x4xi32>) -> tensor<5x1x4x4xi32> {
    %0 = tosa.abs %arg0 : (tensor<5x1x4x4xi32>) -> tensor<5x1x4x4xi32>
    return %0 : tensor<5x1x4x4xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<5x1x4x4xi32>) -> tensor<5x1x4x4xi32>, sym_name = "abs_int"}> ({
  ^bb0(%arg0: tensor<5x1x4x4xi32>):
    %0 = "tosa.abs"(%arg0) : (tensor<5x1x4x4xi32>) -> tensor<5x1x4x4xi32>
    "func.return"(%0) : (tensor<5x1x4x4xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
