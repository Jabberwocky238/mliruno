#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use super::_verify::Tosa as Rules;
use alloc::format;

/// `tosa.transpose`: Transpose operator.
///
/// Permutes the dimensions of the input tensor input1 based on the perms
/// argument. Each value in the perms list must be a valid dimension of the
/// input tensor and may not be repeated.
#[mlir::op(
    "tosa.transpose",
    format = "$input1 attr-dict `:` functional-type($input1, $output)",
    results(output),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        TosaOp,
        TosaResolvableShapeOperands
    ),
    effects(),
    ods("perms" = C::DenseArray {
        elem: Elem::Int(32),
        order: None,
        min: None
    }),
    kinds(
        operands = [K::Tensor],
        results = [K::Tensor]
    ),
    types(
        "input1" = Tp::Or(&[
            Tp::UnrankedTensor,
            Tp::And(&[
                Tp::RankedTensor,
                Tp::DimsNonZero,
                Tp::Rank(
                    Cmp::Ge,
                    1
                )
            ])
        ]),
        "output" = Tp::Or(&[
            Tp::UnrankedTensor,
            Tp::And(&[
                Tp::RankedTensor,
                Tp::DimsNonZero,
                Tp::Rank(
                    Cmp::Ge,
                    1
                )
            ])
        ])
    ),
    matches("all of {input1, output} have same element type" = Same(
        What::Elem,
        &[
            "input1",
            "output"
        ]
    )),
    verifier
)]
pub struct TransposeOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[attr(dense = "i32")]
    pub perms: Attribute<'a>,
    pub input1_ty: Type<'a>,
    pub output: Type<'a>,
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> crate::VerifyOp<'a> for TransposeOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let __inputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().operands(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let input = __inputs.first().filter(|_| __inputs.len() == v.ssa().operands(op).len());
            if let (Some(r), Some(perms)) = (input.and_then(Rules::rank), Rules::ints(v.ssa(), op, "perms"))
                && perms.len() != r
            {
                return Err(format!("expected perms attribute to have size {r} (input rank) but got size {}", perms.len()));
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept transpose_accept_0 {
            input: r#"func.func @test_transpose(%arg0: tensor<1x2x3xi32>) -> () {
  %1 = tosa.transpose %arg0 {perms = array<i32: 1, 2, 0>}: (tensor<1x2x3xi32>)  -> tensor<2x3x1xi32>
  return
}
"#,
            custom: r#"module {
  func.func @test_transpose(%arg0: tensor<1x2x3xi32>) {
    %0 = tosa.transpose %arg0 {perms = array<i32: 1, 2, 0>} : (tensor<1x2x3xi32>) -> tensor<2x3x1xi32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x2x3xi32>) -> (), sym_name = "test_transpose"}> ({
  ^bb0(%arg0: tensor<1x2x3xi32>):
    %0 = "tosa.transpose"(%arg0) <{perms = array<i32: 1, 2, 0>}> : (tensor<1x2x3xi32>) -> tensor<2x3x1xi32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept transpose_accept_1 {
            input: r#"func.func @test_transpose_dyn_multiple_2d(%arg0: tensor<?x?xf32>) -> () {
  %1 = tosa.transpose %arg0 {perms = array<i32: 1, 0>}: (tensor<?x?xf32>)  -> tensor<?x?xf32>
  return
}
"#,
            custom: r#"module {
  func.func @test_transpose_dyn_multiple_2d(%arg0: tensor<?x?xf32>) {
    %0 = tosa.transpose %arg0 {perms = array<i32: 1, 0>} : (tensor<?x?xf32>) -> tensor<?x?xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x?xf32>) -> (), sym_name = "test_transpose_dyn_multiple_2d"}> ({
  ^bb0(%arg0: tensor<?x?xf32>):
    %0 = "tosa.transpose"(%arg0) <{perms = array<i32: 1, 0>}> : (tensor<?x?xf32>) -> tensor<?x?xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept transpose_accept_2 {
            input: r#"func.func @test_transpose_dyn(%arg0: tensor<1x?x3x4xi32>) -> () {
  %1 = tosa.transpose %arg0 {perms = array<i32: 1, 3, 0, 2>}: (tensor<1x?x3x4xi32>)  -> tensor<?x4x1x3xi32>
  return
}
"#,
            custom: r#"module {
  func.func @test_transpose_dyn(%arg0: tensor<1x?x3x4xi32>) {
    %0 = tosa.transpose %arg0 {perms = array<i32: 1, 3, 0, 2>} : (tensor<1x?x3x4xi32>) -> tensor<?x4x1x3xi32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x?x3x4xi32>) -> (), sym_name = "test_transpose_dyn"}> ({
  ^bb0(%arg0: tensor<1x?x3x4xi32>):
    %0 = "tosa.transpose"(%arg0) <{perms = array<i32: 1, 3, 0, 2>}> : (tensor<1x?x3x4xi32>) -> tensor<?x4x1x3xi32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify transpose_reject_verify_3 {
            input: r#"func.func @test_transpose_rank0_perms() {
  %14 = tensor.empty() : tensor<5x27xi64>
  %72 = tosa.transpose %14 {perms = array<i32> }: (tensor<5x27xi64>) -> tensor<?x?xi64>
  return
}
"#,
            error: r#"'tosa.transpose' op expected perms attribute to have size 2 (input rank) but got size 0"#,
        }
        reject_verify transpose_reject_verify_4 {
            input: r#"func.func @test_scalar_output_transpose(%arg0: tensor<*xf32>) -> tensor<f32> {
  %1 = tosa.transpose %arg0 {perms = array<i32: 2, 0, 1>} : (tensor<*xf32>) -> tensor<f32>
  return %1 : tensor<f32>
}
"#,
            error: r#"'tosa.transpose' op result #0 must be tosa-conformant tensor of at least rank 1, but got 'tensor<f32>'"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::VerifyOp<'a> for TransposeOp<'a> {}
