#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use super::_verify::Tosa as Rules;
use crate::Attribute;
use alloc::format;

/// `tosa.dim`: Extract size of dimension from input tensor.
///
/// Returns a length 1 shape_t of the size of the input tensor for the given axis.
#[mlir::op(
    "tosa.dim",
    format = "$input1 attr-dict `:` functional-type($input1, $output)",
    results(output),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        TosaOp,
        TosaResolvableShapeOperands,
        TosaShapeOperator
    ),
    effects(),
    ods("axis" = C::Int {
        width: 32,
        sign: Sign::Signless,
        min: None,
        cases: None
    }),
    kinds(operands = [K::Tensor]),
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
        "output" = Tp::Dialect("tosa.shape")
    ),
    verifier
)]
pub struct DimOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[attr(int = "i32")]
    pub axis: Attribute<'a>,
    pub input1_ty: Type<'a>,
    #[dtype(strip = "tosa.shape")]
    pub output: Type<'a>,
}

impl crate::VerifyOp for DimOp<'_> {
    fn verify(&self, cx: &crate::VerifyCx<'_, '_>) -> Result<(), crate::Invalid> {
        cx.check(|_, op| {
            let input = op.ty.inputs.first().filter(|_| op.ty.inputs.len() == op.operands.len());
            if let Some(out) = op.ty.results.first().and_then(Rules::shape_rank)
                && out != 1
            {
                return Err(format!("expect output shape type to contain one element, got {}", op.ty.results[0]));
            }
            let axis = match crate::op::prop(op, "axis") {
                Some(Attribute::Int { lit, .. }) => lit.trim().parse::<i64>().ok(),
                _ => None,
            };
            if let (Some(r), Some(axis)) = (input.and_then(Rules::rank), axis)
                && (axis < 0 || axis >= r as i64)
            {
                return Err(format!("expect axis to be in the range [0, {r}), got {axis}"));
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept dim_accept_0 {
            input: r#"func.func @test_dim(%arg0: tensor<1x2x3x4xi32>) {
  %0 = tosa.dim %arg0 {axis = 2 : i32} : (tensor<1x2x3x4xi32>) -> !tosa.shape<1>
  return
}
"#,
            custom: r#"module {
  func.func @test_dim(%arg0: tensor<1x2x3x4xi32>) {
    %0 = tosa.dim %arg0 {axis = 2 : i32} : (tensor<1x2x3x4xi32>) -> !tosa.shape<1>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x2x3x4xi32>) -> (), sym_name = "test_dim"}> ({
  ^bb0(%arg0: tensor<1x2x3x4xi32>):
    %0 = "tosa.dim"(%arg0) <{axis = 2 : i32}> : (tensor<1x2x3x4xi32>) -> !tosa.shape<1>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept dim_accept_1 {
            input: r#"func.func @test_dim_bf16(%0: tensor<6x4x6x9xbf16>) {
  %1 = tosa.dim %0 {axis = 1 : i32} : (tensor<6x4x6x9xbf16>) -> !tosa.shape<1>
  return
}
"#,
            custom: r#"module {
  func.func @test_dim_bf16(%arg0: tensor<6x4x6x9xbf16>) {
    %0 = tosa.dim %arg0 {axis = 1 : i32} : (tensor<6x4x6x9xbf16>) -> !tosa.shape<1>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<6x4x6x9xbf16>) -> (), sym_name = "test_dim_bf16"}> ({
  ^bb0(%arg0: tensor<6x4x6x9xbf16>):
    %0 = "tosa.dim"(%arg0) <{axis = 1 : i32}> : (tensor<6x4x6x9xbf16>) -> !tosa.shape<1>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept dim_accept_2 {
            input: r#"func.func @test_fold_dim(%arg0: tensor<6xi32>) -> !tosa.shape<1> {
  %dim = tosa.dim %arg0 {axis = 0 : i32} : (tensor<6xi32>) -> !tosa.shape<1>
  return %dim : !tosa.shape<1>
}
"#,
            custom: r#"module {
  func.func @test_fold_dim(%arg0: tensor<6xi32>) -> !tosa.shape<1> {
    %0 = tosa.dim %arg0 {axis = 0 : i32} : (tensor<6xi32>) -> !tosa.shape<1>
    return %0 : !tosa.shape<1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<6xi32>) -> !tosa.shape<1>, sym_name = "test_fold_dim"}> ({
  ^bb0(%arg0: tensor<6xi32>):
    %0 = "tosa.dim"(%arg0) <{axis = 0 : i32}> : (tensor<6xi32>) -> !tosa.shape<1>
    "func.return"(%0) : (!tosa.shape<1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify dim_reject_verify_3 {
            input: r#"func.func @test_dim_scalar(%arg0: tensor<i32>) -> !tosa.shape<1> {
  %0 = tosa.dim %arg0 {axis = 4 : i32} : (tensor<i32>) -> !tosa.shape<1>
  return %0 : !tosa.shape<1>
}
"#,
            error: r#"'tosa.dim' op operand #0 must be tosa-conformant tensor of at least rank 1, but got 'tensor<i32>'"#,
        }
        reject_verify dim_reject_verify_4 {
            input: r#"func.func @test_dim_invalid_axis(%arg0: tensor<1x2x3xi32>) -> !tosa.shape<1> {
  %0 = tosa.dim %arg0 {axis = 4 : i32} : (tensor<1x2x3xi32>) -> !tosa.shape<1>
  return %0 : !tosa.shape<1>
}
"#,
            error: r#"'tosa.dim' op expect axis to be in the range [0, 3), got 4"#,
        }
    }
}
