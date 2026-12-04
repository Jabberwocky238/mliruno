#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.cos`: Elementwise cos operator.
///
/// Elementwise cosine operation for values given in radians.
#[mlir::op(
    "tosa.cos",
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
            ]),
            Tp::Elem(&Tp::AnyFloat)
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
            Tp::Elem(&Tp::AnyFloat)
        ])
    )
)]
pub struct CosOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    pub input1_ty: Type<'a>,
    pub output: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cos_accept_0 {
            input: r#"func.func @test_cos(%arg0: tensor<13x21x3xf32>) -> tensor<13x21x3xf32> {
  %0 = tosa.cos %arg0 : (tensor<13x21x3xf32>) -> tensor<13x21x3xf32>
  return %0 : tensor<13x21x3xf32>
}
"#,
            custom: r#"module {
  func.func @test_cos(%arg0: tensor<13x21x3xf32>) -> tensor<13x21x3xf32> {
    %0 = tosa.cos %arg0 : (tensor<13x21x3xf32>) -> tensor<13x21x3xf32>
    return %0 : tensor<13x21x3xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<13x21x3xf32>) -> tensor<13x21x3xf32>, sym_name = "test_cos"}> ({
  ^bb0(%arg0: tensor<13x21x3xf32>):
    %0 = "tosa.cos"(%arg0) : (tensor<13x21x3xf32>) -> tensor<13x21x3xf32>
    "func.return"(%0) : (tensor<13x21x3xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cos_accept_1 {
            input: r#"func.func @cos_fp(%arg0: tensor<44x49x51xf32>) -> tensor<44x49x51xf32> {
  %res = tosa.cos %arg0  : (tensor<44x49x51xf32>) -> tensor<44x49x51xf32>
  return %res : tensor<44x49x51xf32>
}
"#,
            custom: r#"module {
  func.func @cos_fp(%arg0: tensor<44x49x51xf32>) -> tensor<44x49x51xf32> {
    %0 = tosa.cos %arg0 : (tensor<44x49x51xf32>) -> tensor<44x49x51xf32>
    return %0 : tensor<44x49x51xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<44x49x51xf32>) -> tensor<44x49x51xf32>, sym_name = "cos_fp"}> ({
  ^bb0(%arg0: tensor<44x49x51xf32>):
    %0 = "tosa.cos"(%arg0) : (tensor<44x49x51xf32>) -> tensor<44x49x51xf32>
    "func.return"(%0) : (tensor<44x49x51xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
