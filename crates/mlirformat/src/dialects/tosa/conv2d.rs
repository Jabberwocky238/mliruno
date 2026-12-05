#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.conv2d`: 2D Convolution operator.
///
/// Performs a 2D convolution over the given tensor input, using the weight
/// tensor. Implementations may choose to skip calculation of multiplies in
/// the padding area.
///
/// This operation is not pure. Undefined behaviour may occur if the accumulated
/// result overflows.
#[mlir::op(
    "tosa.conv2d",
    verifier,
    format = "$input `,` $weight `,` $bias `,` $input_zp `,` $weight_zp attr-dict `:` functional-type($input $weight $bias $input_zp $weight_zp, $output)",
    results(output),
    traits(
        TosaOp,
        TosaResolvableShapeOperands
    ),
    effects(),
    ods("local_bound" = C::Bool),
    kinds(
        operands = [
            K::Tensor,
            K::Tensor,
            K::Tensor,
            K::Any,
            K::Any
        ],
        results = [K::Tensor]
    ),
    types(
        "input" = Tp::Or(&[
            Tp::UnrankedTensor,
            Tp::And(&[
                Tp::RankedTensor,
                Tp::DimsNonZero,
                Tp::HasRank,
                Tp::Rank(
                    Cmp::Eq,
                    4
                )
            ])
        ]),
        "weight" = Tp::Or(&[
            Tp::UnrankedTensor,
            Tp::And(&[
                Tp::RankedTensor,
                Tp::DimsNonZero,
                Tp::HasRank,
                Tp::Rank(
                    Cmp::Eq,
                    4
                )
            ])
        ]),
        "bias" = Tp::Or(&[
            Tp::UnrankedTensor,
            Tp::And(&[
                Tp::RankedTensor,
                Tp::DimsNonZero,
                Tp::HasRank,
                Tp::Rank(
                    Cmp::Eq,
                    1
                )
            ])
        ]),
        "input_zp" = Tp::Or(&[
            Tp::And(&[
                Tp::UnrankedTensor,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        None,
                        Some(Sign::Unsigned)
                    ),
                    Tp::Int(
                        None,
                        Some(Sign::Signless)
                    ),
                    Tp::AnyFloat
                ]))
            ]),
            Tp::And(&[
                Tp::RankedTensor,
                Tp::DimsNonZero,
                Tp::HasRank,
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::DimsOne,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        None,
                        Some(Sign::Unsigned)
                    ),
                    Tp::Int(
                        None,
                        Some(Sign::Signless)
                    ),
                    Tp::AnyFloat
                ]))
            ])
        ]),
        "weight_zp" = Tp::Or(&[
            Tp::And(&[
                Tp::UnrankedTensor,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        None,
                        Some(Sign::Unsigned)
                    ),
                    Tp::Int(
                        None,
                        Some(Sign::Signless)
                    ),
                    Tp::AnyFloat
                ]))
            ]),
            Tp::And(&[
                Tp::RankedTensor,
                Tp::DimsNonZero,
                Tp::HasRank,
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::DimsOne,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        None,
                        Some(Sign::Unsigned)
                    ),
                    Tp::Int(
                        None,
                        Some(Sign::Signless)
                    ),
                    Tp::AnyFloat
                ]))
            ])
        ]),
        "acc_type" = Tp::Or(&[
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(48),
                Some(Sign::Signless)
            ),
            Tp::Float(FloatKind::F16),
            Tp::Float(FloatKind::F32)
        ]),
        "output" = Tp::Or(&[
            Tp::UnrankedTensor,
            Tp::And(&[
                Tp::RankedTensor,
                Tp::DimsNonZero,
                Tp::HasRank,
                Tp::Rank(
                    Cmp::Eq,
                    4
                )
            ])
        ])
    )
)]
pub struct Conv2DOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[slot(weight_ty)]
    pub weight: ValueId,
    #[slot(bias_ty)]
    pub bias: ValueId,
    #[slot(input_zp_ty)]
    pub input_zp: ValueId,
    #[slot(weight_zp_ty)]
    pub weight_zp: ValueId,
    #[attr(dense = "i64")]
    pub pad: Attribute<'a>,
    #[attr(dense = "i64")]
    pub stride: Attribute<'a>,
    #[attr(dense = "i64")]
    pub dilation: Attribute<'a>,
    pub acc_type: Attribute<'a>,
    #[attr(default = "false", optional)]
    pub local_bound: Option<Attribute<'a>>,
    pub input_ty: Type<'a>,
    pub weight_ty: Type<'a>,
    pub bias_ty: Type<'a>,
    pub input_zp_ty: Type<'a>,
    pub weight_zp_ty: Type<'a>,
    pub output: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for Conv2DOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            super::Rules::window_attrs(ssa, op, &[("pad", 0), ("stride", 1), ("dilation", 1)])?;
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept conv2d_accept_0 {
            input: r#"func.func @conv2d_int(%arg0: tensor<1x4x4x1xi8>, %arg1: tensor<2x3x3x1xi8>, %arg2: tensor<2xi32>, %arg3: tensor<1xi8>, %arg4: tensor<1xi8>) -> tensor<1x2x2x2xi32> {
  %res = tosa.conv2d %arg0, %arg1, %arg2, %arg3, %arg4 {pad = array<i64: 0, 0, 0, 0>, stride = array<i64: 1, 1>, dilation = array<i64: 1, 1>, acc_type = i32, local_bound = false} : (tensor<1x4x4x1xi8>, tensor<2x3x3x1xi8>, tensor<2xi32>, tensor<1xi8>, tensor<1xi8>) -> tensor<1x2x2x2xi32>
  return %res : tensor<1x2x2x2xi32>
}
"#,
            custom: r#"module {
  func.func @conv2d_int(%arg0: tensor<1x4x4x1xi8>, %arg1: tensor<2x3x3x1xi8>, %arg2: tensor<2xi32>, %arg3: tensor<1xi8>, %arg4: tensor<1xi8>) -> tensor<1x2x2x2xi32> {
    %0 = tosa.conv2d %arg0, %arg1, %arg2, %arg3, %arg4 {acc_type = i32, dilation = array<i64: 1, 1>, pad = array<i64: 0, 0, 0, 0>, stride = array<i64: 1, 1>} : (tensor<1x4x4x1xi8>, tensor<2x3x3x1xi8>, tensor<2xi32>, tensor<1xi8>, tensor<1xi8>) -> tensor<1x2x2x2xi32>
    return %0 : tensor<1x2x2x2xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x4x4x1xi8>, tensor<2x3x3x1xi8>, tensor<2xi32>, tensor<1xi8>, tensor<1xi8>) -> tensor<1x2x2x2xi32>, sym_name = "conv2d_int"}> ({
  ^bb0(%arg0: tensor<1x4x4x1xi8>, %arg1: tensor<2x3x3x1xi8>, %arg2: tensor<2xi32>, %arg3: tensor<1xi8>, %arg4: tensor<1xi8>):
    %0 = "tosa.conv2d"(%arg0, %arg1, %arg2, %arg3, %arg4) <{acc_type = i32, dilation = array<i64: 1, 1>, local_bound = false, pad = array<i64: 0, 0, 0, 0>, stride = array<i64: 1, 1>}> : (tensor<1x4x4x1xi8>, tensor<2x3x3x1xi8>, tensor<2xi32>, tensor<1xi8>, tensor<1xi8>) -> tensor<1x2x2x2xi32>
    "func.return"(%0) : (tensor<1x2x2x2xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept conv2d_accept_1 {
            input: r#"func.func @test_conv2d(%arg0: tensor<1x4x4x4xf32>, %arg1: tensor<8x1x1x4xf32>, %arg2: tensor<8xf32>, %arg3: tensor<1xf32>, %arg4: tensor<1xf32>) -> tensor<1x4x4x8xf32> {
  %0 = tosa.conv2d %arg0, %arg1, %arg2, %arg3, %arg4 {acc_type = f32, dilation = array<i64: 1, 1>, pad = array<i64: 0, 0, 0, 0>, stride = array<i64: 1, 1>, local_bound = true} : (tensor<1x4x4x4xf32>, tensor<8x1x1x4xf32>, tensor<8xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<1x4x4x8xf32>
  return %0 : tensor<1x4x4x8xf32>
}
"#,
            custom: r#"module {
  func.func @test_conv2d(%arg0: tensor<1x4x4x4xf32>, %arg1: tensor<8x1x1x4xf32>, %arg2: tensor<8xf32>, %arg3: tensor<1xf32>, %arg4: tensor<1xf32>) -> tensor<1x4x4x8xf32> {
    %0 = tosa.conv2d %arg0, %arg1, %arg2, %arg3, %arg4 {acc_type = f32, dilation = array<i64: 1, 1>, local_bound = true, pad = array<i64: 0, 0, 0, 0>, stride = array<i64: 1, 1>} : (tensor<1x4x4x4xf32>, tensor<8x1x1x4xf32>, tensor<8xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<1x4x4x8xf32>
    return %0 : tensor<1x4x4x8xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x4x4x4xf32>, tensor<8x1x1x4xf32>, tensor<8xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<1x4x4x8xf32>, sym_name = "test_conv2d"}> ({
  ^bb0(%arg0: tensor<1x4x4x4xf32>, %arg1: tensor<8x1x1x4xf32>, %arg2: tensor<8xf32>, %arg3: tensor<1xf32>, %arg4: tensor<1xf32>):
    %0 = "tosa.conv2d"(%arg0, %arg1, %arg2, %arg3, %arg4) <{acc_type = f32, dilation = array<i64: 1, 1>, local_bound = true, pad = array<i64: 0, 0, 0, 0>, stride = array<i64: 1, 1>}> : (tensor<1x4x4x4xf32>, tensor<8x1x1x4xf32>, tensor<8xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<1x4x4x8xf32>
    "func.return"(%0) : (tensor<1x4x4x8xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept conv2d_accept_2 {
            input: r#"func.func @test_conv2d_unranked_input(%arg0: tensor<*xf32>, %arg1: tensor<8x1x1x4xf32>, %arg2: tensor<8xf32>, %arg3: tensor<1xf32>, %arg4: tensor<1xf32>) -> tensor<1x4x4x8xf32> {
  %0 = tosa.conv2d %arg0, %arg1, %arg2, %arg3, %arg4 {acc_type = f32, dilation = array<i64: 1, 1>, pad = array<i64: 0, 0, 0, 0>, stride = array<i64: 1, 1>, local_bound = true} : (tensor<*xf32>, tensor<8x1x1x4xf32>, tensor<8xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<1x4x4x8xf32>
  return %0 : tensor<1x4x4x8xf32>
}
"#,
            custom: r#"module {
  func.func @test_conv2d_unranked_input(%arg0: tensor<*xf32>, %arg1: tensor<8x1x1x4xf32>, %arg2: tensor<8xf32>, %arg3: tensor<1xf32>, %arg4: tensor<1xf32>) -> tensor<1x4x4x8xf32> {
    %0 = tosa.conv2d %arg0, %arg1, %arg2, %arg3, %arg4 {acc_type = f32, dilation = array<i64: 1, 1>, local_bound = true, pad = array<i64: 0, 0, 0, 0>, stride = array<i64: 1, 1>} : (tensor<*xf32>, tensor<8x1x1x4xf32>, tensor<8xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<1x4x4x8xf32>
    return %0 : tensor<1x4x4x8xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<*xf32>, tensor<8x1x1x4xf32>, tensor<8xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<1x4x4x8xf32>, sym_name = "test_conv2d_unranked_input"}> ({
  ^bb0(%arg0: tensor<*xf32>, %arg1: tensor<8x1x1x4xf32>, %arg2: tensor<8xf32>, %arg3: tensor<1xf32>, %arg4: tensor<1xf32>):
    %0 = "tosa.conv2d"(%arg0, %arg1, %arg2, %arg3, %arg4) <{acc_type = f32, dilation = array<i64: 1, 1>, local_bound = true, pad = array<i64: 0, 0, 0, 0>, stride = array<i64: 1, 1>}> : (tensor<*xf32>, tensor<8x1x1x4xf32>, tensor<8xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<1x4x4x8xf32>
    "func.return"(%0) : (tensor<1x4x4x8xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
