#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.avg_pool2d_adaptive`: Performs average pooling on the input with shape operands.
///
/// This performs an average pooling over the given input tensor. A sliding
/// window of size given by <kernel size> is passed over the input tensor, with
/// the mean value being placed in the output tensor. When calculating the
/// average, only the number of valid input tensor values, but not padding, are
/// used to calculate the divisor. Compared to avg_pool2d, the kernel/stride/
/// pad values are provided as inputs.
#[mlir::op(
    "tosa.avg_pool2d_adaptive",
    format = "$input `,` $input_zp `,` $output_zp `,` $kernel `,` $stride `,` $pad attr-dict `:` functional-type($input $input_zp $output_zp $kernel $stride $pad, $output)",
    results(output),
    traits(
        TosaOp,
        TosaResolvableShapeOperands
    ),
    effects(),
    kinds(
        operands = [
            K::Tensor,
            K::Any,
            K::Any,
            K::Any,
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
        "output_zp" = Tp::Or(&[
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
pub struct AvgPool2dAdaptiveOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[slot(input_zp_ty)]
    pub input_zp: ValueId,
    #[slot(output_zp_ty)]
    pub output_zp: ValueId,
    #[slot(kernel_ty)]
    pub kernel: ValueId,
    #[slot(stride_ty)]
    pub stride: ValueId,
    #[slot(pad_ty)]
    pub pad: ValueId,
    pub acc_type: Attribute<'a>,
    pub input_ty: Type<'a>,
    pub input_zp_ty: Type<'a>,
    pub output_zp_ty: Type<'a>,
    pub kernel_ty: Type<'a>,
    pub stride_ty: Type<'a>,
    pub pad_ty: Type<'a>,
    pub output: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept avg_pool2d_adaptive_accept_0 {
            input: r#"func.func @canonicalize_avg_pool2d_adaptive(%arg0: tensor<1x7x7x9xf32>, %input_zp: tensor<1xf32>, %output_zp: tensor<1xf32>) -> tensor<1x7x7x9xf32> {
  %kernel = tosa.const_shape {values = dense<[3, 3]> : tensor<2xindex>} : () -> !tosa.shape<2>
  %stride = tosa.const_shape {values = dense<[1, 1]> : tensor<2xindex>} : () -> !tosa.shape<2>
  %pad = tosa.const_shape {values = dense<[1, 1, 1, 1]> : tensor<4xindex>} : () -> !tosa.shape<4>
  %0 = tosa.avg_pool2d_adaptive %arg0, %input_zp, %output_zp, %kernel, %stride, %pad {acc_type = f32} :
         (tensor<1x7x7x9xf32>, tensor<1xf32>, tensor<1xf32>, !tosa.shape<2>, !tosa.shape<2>, !tosa.shape<4>) -> tensor<1x7x7x9xf32>
  return %0 : tensor<1x7x7x9xf32>
}
"#,
            custom: r#"module {
  func.func @canonicalize_avg_pool2d_adaptive(%arg0: tensor<1x7x7x9xf32>, %arg1: tensor<1xf32>, %arg2: tensor<1xf32>) -> tensor<1x7x7x9xf32> {
    %0 = tosa.const_shape  {values = dense<3> : tensor<2xindex>} : () -> !tosa.shape<2>
    %1 = tosa.const_shape  {values = dense<1> : tensor<2xindex>} : () -> !tosa.shape<2>
    %2 = tosa.const_shape  {values = dense<1> : tensor<4xindex>} : () -> !tosa.shape<4>
    %3 = tosa.avg_pool2d_adaptive %arg0, %arg1, %arg2, %0, %1, %2 {acc_type = f32} : (tensor<1x7x7x9xf32>, tensor<1xf32>, tensor<1xf32>, !tosa.shape<2>, !tosa.shape<2>, !tosa.shape<4>) -> tensor<1x7x7x9xf32>
    return %3 : tensor<1x7x7x9xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x7x7x9xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<1x7x7x9xf32>, sym_name = "canonicalize_avg_pool2d_adaptive"}> ({
  ^bb0(%arg0: tensor<1x7x7x9xf32>, %arg1: tensor<1xf32>, %arg2: tensor<1xf32>):
    %0 = "tosa.const_shape"() <{values = dense<3> : tensor<2xindex>}> : () -> !tosa.shape<2>
    %1 = "tosa.const_shape"() <{values = dense<1> : tensor<2xindex>}> : () -> !tosa.shape<2>
    %2 = "tosa.const_shape"() <{values = dense<1> : tensor<4xindex>}> : () -> !tosa.shape<4>
    %3 = "tosa.avg_pool2d_adaptive"(%arg0, %arg1, %arg2, %0, %1, %2) <{acc_type = f32}> : (tensor<1x7x7x9xf32>, tensor<1xf32>, tensor<1xf32>, !tosa.shape<2>, !tosa.shape<2>, !tosa.shape<4>) -> tensor<1x7x7x9xf32>
    "func.return"(%3) : (tensor<1x7x7x9xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept avg_pool2d_adaptive_accept_1 {
            input: r#"func.func @test_avg_pool2d_adaptive_non_const_zps(%arg0: tensor<1x32x32x8xf32>, %input_zp: tensor<1xf32>, %output_zp: tensor<1xf32>) -> tensor<1x32x32x8xf32> {
  %kernel = tosa.const_shape {values = dense<[1, 1]> : tensor<2xindex>} : () -> !tosa.shape<2>
  %stride = tosa.const_shape {values = dense<[1, 1]> : tensor<2xindex>} : () -> !tosa.shape<2>
  %pad = tosa.const_shape {values = dense<[0, 0, 0, 0]> : tensor<4xindex>} : () -> !tosa.shape<4>
  %0 = "tosa.avg_pool2d_adaptive"(%arg0, %input_zp, %output_zp, %kernel, %stride, %pad) {acc_type = f32} :
         (tensor<1x32x32x8xf32>, tensor<1xf32>, tensor<1xf32>, !tosa.shape<2>, !tosa.shape<2>, !tosa.shape<4>) -> tensor<1x32x32x8xf32>
  return %0 : tensor<1x32x32x8xf32>
}
"#,
            custom: r#"module {
  func.func @test_avg_pool2d_adaptive_non_const_zps(%arg0: tensor<1x32x32x8xf32>, %arg1: tensor<1xf32>, %arg2: tensor<1xf32>) -> tensor<1x32x32x8xf32> {
    %0 = tosa.const_shape  {values = dense<1> : tensor<2xindex>} : () -> !tosa.shape<2>
    %1 = tosa.const_shape  {values = dense<1> : tensor<2xindex>} : () -> !tosa.shape<2>
    %2 = tosa.const_shape  {values = dense<0> : tensor<4xindex>} : () -> !tosa.shape<4>
    %3 = tosa.avg_pool2d_adaptive %arg0, %arg1, %arg2, %0, %1, %2 {acc_type = f32} : (tensor<1x32x32x8xf32>, tensor<1xf32>, tensor<1xf32>, !tosa.shape<2>, !tosa.shape<2>, !tosa.shape<4>) -> tensor<1x32x32x8xf32>
    return %3 : tensor<1x32x32x8xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x32x32x8xf32>, tensor<1xf32>, tensor<1xf32>) -> tensor<1x32x32x8xf32>, sym_name = "test_avg_pool2d_adaptive_non_const_zps"}> ({
  ^bb0(%arg0: tensor<1x32x32x8xf32>, %arg1: tensor<1xf32>, %arg2: tensor<1xf32>):
    %0 = "tosa.const_shape"() <{values = dense<1> : tensor<2xindex>}> : () -> !tosa.shape<2>
    %1 = "tosa.const_shape"() <{values = dense<1> : tensor<2xindex>}> : () -> !tosa.shape<2>
    %2 = "tosa.const_shape"() <{values = dense<0> : tensor<4xindex>}> : () -> !tosa.shape<4>
    %3 = "tosa.avg_pool2d_adaptive"(%arg0, %arg1, %arg2, %0, %1, %2) <{acc_type = f32}> : (tensor<1x32x32x8xf32>, tensor<1xf32>, tensor<1xf32>, !tosa.shape<2>, !tosa.shape<2>, !tosa.shape<4>) -> tensor<1x32x32x8xf32>
    "func.return"(%3) : (tensor<1x32x32x8xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept avg_pool2d_adaptive_accept_2 {
            input: r#"func.func @test_avg_pool2d_adaptive_i8(%arg0: tensor<1x7x7x9xi8>) -> tensor<1x7x7x9xi8> {
  %input_zp = "tosa.const"() <{values = dense<0> : tensor<1xi8>}> : () -> tensor<1xi8>
  %output_zp = "tosa.const"() <{values = dense<0> : tensor<1xi8>}> : () -> tensor<1xi8>
  %kernel = tosa.const_shape {values = dense<[2, 2]> : tensor<2xindex>} : () -> !tosa.shape<2>
  %stride = tosa.const_shape {values = dense<[1, 1]> : tensor<2xindex>} : () -> !tosa.shape<2>
  %pad = tosa.const_shape {values = dense<[0, 1, 0, 1]> : tensor<4xindex>} : () -> !tosa.shape<4>
  %0 = tosa.avg_pool2d_adaptive %arg0, %input_zp, %output_zp, %kernel, %stride, %pad {acc_type = i32} : (tensor<1x7x7x9xi8>, tensor<1xi8>, tensor<1xi8>, !tosa.shape<2>, !tosa.shape<2>, !tosa.shape<4>) -> tensor<1x7x7x9xi8>
  return %0 : tensor<1x7x7x9xi8>
}
"#,
            custom: r#"module {
  func.func @test_avg_pool2d_adaptive_i8(%arg0: tensor<1x7x7x9xi8>) -> tensor<1x7x7x9xi8> {
    %0 = "tosa.const"() <{values = dense<0> : tensor<1xi8>}> : () -> tensor<1xi8>
    %1 = "tosa.const"() <{values = dense<0> : tensor<1xi8>}> : () -> tensor<1xi8>
    %2 = tosa.const_shape  {values = dense<2> : tensor<2xindex>} : () -> !tosa.shape<2>
    %3 = tosa.const_shape  {values = dense<1> : tensor<2xindex>} : () -> !tosa.shape<2>
    %4 = tosa.const_shape  {values = dense<[0, 1, 0, 1]> : tensor<4xindex>} : () -> !tosa.shape<4>
    %5 = tosa.avg_pool2d_adaptive %arg0, %0, %1, %2, %3, %4 {acc_type = i32} : (tensor<1x7x7x9xi8>, tensor<1xi8>, tensor<1xi8>, !tosa.shape<2>, !tosa.shape<2>, !tosa.shape<4>) -> tensor<1x7x7x9xi8>
    return %5 : tensor<1x7x7x9xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x7x7x9xi8>) -> tensor<1x7x7x9xi8>, sym_name = "test_avg_pool2d_adaptive_i8"}> ({
  ^bb0(%arg0: tensor<1x7x7x9xi8>):
    %0 = "tosa.const"() <{values = dense<0> : tensor<1xi8>}> : () -> tensor<1xi8>
    %1 = "tosa.const"() <{values = dense<0> : tensor<1xi8>}> : () -> tensor<1xi8>
    %2 = "tosa.const_shape"() <{values = dense<2> : tensor<2xindex>}> : () -> !tosa.shape<2>
    %3 = "tosa.const_shape"() <{values = dense<1> : tensor<2xindex>}> : () -> !tosa.shape<2>
    %4 = "tosa.const_shape"() <{values = dense<[0, 1, 0, 1]> : tensor<4xindex>}> : () -> !tosa.shape<4>
    %5 = "tosa.avg_pool2d_adaptive"(%arg0, %0, %1, %2, %3, %4) <{acc_type = i32}> : (tensor<1x7x7x9xi8>, tensor<1xi8>, tensor<1xi8>, !tosa.shape<2>, !tosa.shape<2>, !tosa.shape<4>) -> tensor<1x7x7x9xi8>
    "func.return"(%5) : (tensor<1x7x7x9xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
