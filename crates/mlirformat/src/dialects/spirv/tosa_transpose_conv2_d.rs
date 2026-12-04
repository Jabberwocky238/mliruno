#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.TransposeConv2D`: Transpose 2D Convolution operator.
///
/// Performs a 2D transposed convolution over the given tensor input, using the
/// weights tensor. Implementations may choose to skip calculation of multiplies
/// by zero at fractional input positions.
///
/// Input and weight have respective zero point values provided in input_zp and weight_zp.
///
/// The behaviour is undefined if the accumulated result overflows or underflows.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_transpose_conv2d
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_transpose_conv2d
///
/// #### Example:
/// ```mlir
/// %6 = spirv.Tosa.TransposeConv2D out_pad = [0, 0, 0, 0], stride = [1, 1], acc_type = <INT48>, local_bound = false, %input, %weight, %bias, %input_zp, %weight_zp : !spirv.arm.tensor<1x13x33x3xi16>, !spirv.arm.tensor<11x1x3x3xi8>, !spirv.arm.tensor<1xi64>, !spirv.arm.tensor<1xi16>, !spirv.arm.tensor<1xi8> -> !spirv.arm.tensor<1x13x35x11xi64>
/// %6 = spirv.Tosa.TransposeConv2D out_pad = [0, 1, 0, 0], stride = [1, 8], acc_type = <FP16>, local_bound = true, %input, %weight, %bias, %input_zp, %weight_zp : !spirv.arm.tensor<10x24x9x13xf16>, !spirv.arm.tensor<14x1x1x13xf16>, !spirv.arm.tensor<14xf16>, !spirv.arm.tensor<1xf16>, !spirv.arm.tensor<1xf16> -> !spirv.arm.tensor<10x25x65x14xf16>
/// ```
///
/// Generic form only (directive `custom<SPIRV_I32_1DArmTensor>`).
#[mlir::op(
    "spirv.Tosa.TransposeConv2D",
    format = "`out_pad` `=` custom<SPIRV_I32_1DArmTensor>($out_pad) `,` `stride` `=` custom<SPIRV_I32_1DArmTensor>($stride) `,` `acc_type` `=` $acc_type `,` `local_bound` `=` $local_bound `,` $input `,` $weight `,` $bias `,` $input_zp `,` $weight_zp attr-dict `:` type($input, $weight, $bias, $input_zp, $weight_zp) `->` type($output)",
    results(output),
    effects(),
    ods(
        "acc_type" = C::DialectCases(
            "spirv.tosa_ext_acc_type",
            Pick::OneOf(&[
                "INT32",
                "FP16",
                "FP32",
                "INT48"
            ])
        ),
        "local_bound" = C::Bool
    ),
    types(
        "input" = Tp::And(&[
            Tp::Dialect("spirv.arm.tensor"),
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                4
            ),
            Tp::Elem(&Tp::Or(&[
                Tp::Int(
                    Some(8),
                    None
                ),
                Tp::Int(
                    Some(16),
                    None
                ),
                Tp::Float(FloatKind::F16),
                Tp::Float(FloatKind::F32),
                Tp::Float(FloatKind::BF16),
                Tp::Float(FloatKind::F8E4M3FN),
                Tp::Float(FloatKind::F8E5M2)
            ]))
        ]),
        "weight" = Tp::And(&[
            Tp::Dialect("spirv.arm.tensor"),
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                4
            ),
            Tp::Elem(&Tp::Or(&[
                Tp::Int(
                    Some(8),
                    Some(Sign::Signless)
                ),
                Tp::Float(FloatKind::F16),
                Tp::Float(FloatKind::F32),
                Tp::Float(FloatKind::BF16),
                Tp::Float(FloatKind::F8E4M3FN),
                Tp::Float(FloatKind::F8E5M2)
            ]))
        ]),
        "bias" = Tp::And(&[
            Tp::Dialect("spirv.arm.tensor"),
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                1
            ),
            Tp::Elem(&Tp::Or(&[
                Tp::Int(
                    Some(32),
                    None
                ),
                Tp::Int(
                    Some(64),
                    None
                ),
                Tp::Float(FloatKind::F16),
                Tp::Float(FloatKind::F32),
                Tp::Float(FloatKind::BF16)
            ]))
        ]),
        "input_zp" = Tp::And(&[
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                1
            )
        ]),
        "weight_zp" = Tp::And(&[
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                1
            )
        ]),
        "output" = Tp::And(&[
            Tp::Dialect("spirv.arm.tensor"),
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                4
            ),
            Tp::Elem(&Tp::Or(&[
                Tp::Int(
                    Some(32),
                    None
                ),
                Tp::Int(
                    Some(64),
                    None
                ),
                Tp::Float(FloatKind::F16),
                Tp::Float(FloatKind::F32),
                Tp::Float(FloatKind::BF16)
            ]))
        ])
    ),
    matches(
        "all of {bias, output} have same element type" = Same(
            What::Elem,
            &[
                "bias",
                "output"
            ]
        ),
        "all of {input, input_zp} have same element type" = Same(
            What::Elem,
            &[
                "input",
                "input_zp"
            ]
        ),
        "all of {weight, weight_zp} have same element type" = Same(
            What::Elem,
            &[
                "weight",
                "weight_zp"
            ]
        )
    )
)]
pub struct TosaTransposeConv2DOp<'a> {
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
    pub out_pad: Attribute<'a>,
    pub stride: Attribute<'a>,
    #[attr(dialect = "spirv.tosa_ext_acc_type")]
    pub acc_type: Attribute<'a>,
    pub local_bound: Attribute<'a>,
    pub input_ty: Type<'a>,
    pub weight_ty: Type<'a>,
    pub bias_ty: Type<'a>,
    pub input_zp_ty: Type<'a>,
    pub weight_zp_ty: Type<'a>,
    pub output: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tosa_transposeconv2d_doc {
            input: r#"spirv.ARM.Graph @g(%input: !spirv.arm.tensor<1x13x33x3xi16>, %weight: !spirv.arm.tensor<11x1x3x3xi8>, %bias: !spirv.arm.tensor<1xi64>, %input_zp: !spirv.arm.tensor<1xi16>, %weight_zp: !spirv.arm.tensor<1xi8>) -> !spirv.arm.tensor<1x13x35x11xi64> {
  %6 = spirv.Tosa.TransposeConv2D out_pad = [0, 0, 0, 0], stride = [1, 1], acc_type = <INT48>, local_bound = false, %input, %weight, %bias, %input_zp, %weight_zp : !spirv.arm.tensor<1x13x33x3xi16>, !spirv.arm.tensor<11x1x3x3xi8>, !spirv.arm.tensor<1xi64>, !spirv.arm.tensor<1xi16>, !spirv.arm.tensor<1xi8> -> !spirv.arm.tensor<1x13x35x11xi64>
  spirv.ARM.GraphOutputs %6 : !spirv.arm.tensor<1x13x35x11xi64>
}
"#,
            custom: r#"module {
  spirv.ARM.Graph @g(%arg0: !spirv.arm.tensor<1x13x33x3xi16>, %arg1: !spirv.arm.tensor<11x1x3x3xi8>, %arg2: !spirv.arm.tensor<1xi64>, %arg3: !spirv.arm.tensor<1xi16>, %arg4: !spirv.arm.tensor<1xi8>) -> !spirv.arm.tensor<1x13x35x11xi64> {
    %0 = spirv.Tosa.TransposeConv2D out_pad = [0, 0, 0, 0], stride = [1, 1], acc_type = <INT48>, local_bound = false, %arg0, %arg1, %arg2, %arg3, %arg4 : !spirv.arm.tensor<1x13x33x3xi16>, !spirv.arm.tensor<11x1x3x3xi8>, !spirv.arm.tensor<1xi64>, !spirv.arm.tensor<1xi16>, !spirv.arm.tensor<1xi8> -> !spirv.arm.tensor<1x13x35x11xi64>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<1x13x35x11xi64>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<1x13x33x3xi16>, !spirv.arm.tensor<11x1x3x3xi8>, !spirv.arm.tensor<1xi64>, !spirv.arm.tensor<1xi16>, !spirv.arm.tensor<1xi8>) -> !spirv.arm.tensor<1x13x35x11xi64>, sym_name = "g"}> ({
  ^bb0(%arg0: !spirv.arm.tensor<1x13x33x3xi16>, %arg1: !spirv.arm.tensor<11x1x3x3xi8>, %arg2: !spirv.arm.tensor<1xi64>, %arg3: !spirv.arm.tensor<1xi16>, %arg4: !spirv.arm.tensor<1xi8>):
    %0 = "spirv.Tosa.TransposeConv2D"(%arg0, %arg1, %arg2, %arg3, %arg4) <{acc_type = #spirv.tosa_ext_acc_type<INT48>, local_bound = false, out_pad = dense<0> : !spirv.arm.tensor<4xi32>, stride = dense<1> : !spirv.arm.tensor<2xi32>}> : (!spirv.arm.tensor<1x13x33x3xi16>, !spirv.arm.tensor<11x1x3x3xi8>, !spirv.arm.tensor<1xi64>, !spirv.arm.tensor<1xi16>, !spirv.arm.tensor<1xi8>) -> !spirv.arm.tensor<1x13x35x11xi64>
    "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<1x13x35x11xi64>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
