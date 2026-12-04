#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.AvgPool2D`: Performs average pooling on the input.
///
/// Performs an average pooling over the given input tensor. A sliding
/// window of size given by <kernel size> is passed over the input tensor, with
/// the mean value being placed in the output tensor. When calculating the
/// average, only the number of valid input tensor values, but not padding, are
/// used to calculate the divisor. The behaviour is undefined if the accumulated
/// result overflows or underflows.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_avg_pool2d
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_avg_pool2d
///
/// #### Example:
/// ```mlir
/// %6 = spirv.Tosa.AvgPool2D kernel = [3, 3], stride = [1, 2], pad = [0, 1, 0, 0], acc_type = <INT32>, %input, %input_zp, %output_zp : !spirv.arm.tensor<1x3x65537x1xi8>, !spirv.arm.tensor<1xi8>, !spirv.arm.tensor<1xi8> -> !spirv.arm.tensor<1x2x32768x1xi8>
/// %6 = spirv.Tosa.AvgPool2D kernel = [2, 2], stride = [1, 1], pad = [1, 0, 0, 0], acc_type = <FP32>, %input, %input_zp, %output_zp : !spirv.arm.tensor<1x2x65533x2xf32>, !spirv.arm.tensor<1xf32>, !spirv.arm.tensor<1xf32> -> !spirv.arm.tensor<1x2x65532x2xf32>
/// ```
///
/// Generic form only (directive `custom<SPIRV_I32_1DArmTensor>`).
#[mlir::op(
    "spirv.Tosa.AvgPool2D",
    format = "`kernel` `=` custom<SPIRV_I32_1DArmTensor>($kernel) `,` `stride` `=` custom<SPIRV_I32_1DArmTensor>($stride) `,` `pad` `=` custom<SPIRV_I32_1DArmTensor>($pad) `,` `acc_type` `=` $acc_type `,` $input `,` $input_zp `,` $output_zp attr-dict `:` type($input, $input_zp, $output_zp) `->` type($output)",
    results(output),
    effects(),
    ods("acc_type" = C::DialectCases(
        "spirv.tosa_ext_acc_type",
        Pick::OneOf(&[
            "INT32",
            "FP16",
            "FP32",
            "INT48"
        ])
    )),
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
        "input_zp" = Tp::And(&[
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                1
            )
        ]),
        "output_zp" = Tp::And(&[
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
        ])
    ),
    matches("all of {input, input_zp, output, output_zp} have same element type" = Same(
        What::Elem,
        &[
            "input",
            "input_zp",
            "output",
            "output_zp"
        ]
    ))
)]
pub struct TosaAvgPool2DOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[slot(input_zp_ty)]
    pub input_zp: ValueId,
    #[slot(output_zp_ty)]
    pub output_zp: ValueId,
    pub kernel: Attribute<'a>,
    pub stride: Attribute<'a>,
    pub pad: Attribute<'a>,
    #[attr(dialect = "spirv.tosa_ext_acc_type")]
    pub acc_type: Attribute<'a>,
    pub input_ty: Type<'a>,
    pub input_zp_ty: Type<'a>,
    pub output_zp_ty: Type<'a>,
    pub output: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tosa_avgpool2d_doc {
            input: r#"spirv.ARM.Graph @g(%input: !spirv.arm.tensor<1x3x65537x1xi8>, %input_zp: !spirv.arm.tensor<1xi8>, %output_zp: !spirv.arm.tensor<1xi8>) -> !spirv.arm.tensor<1x2x32768x1xi8> {
  %6 = spirv.Tosa.AvgPool2D kernel = [3, 3], stride = [1, 2], pad = [0, 1, 0, 0], acc_type = <INT32>, %input, %input_zp, %output_zp : !spirv.arm.tensor<1x3x65537x1xi8>, !spirv.arm.tensor<1xi8>, !spirv.arm.tensor<1xi8> -> !spirv.arm.tensor<1x2x32768x1xi8>
  spirv.ARM.GraphOutputs %6 : !spirv.arm.tensor<1x2x32768x1xi8>
}
"#,
            custom: r#"module {
  spirv.ARM.Graph @g(%arg0: !spirv.arm.tensor<1x3x65537x1xi8>, %arg1: !spirv.arm.tensor<1xi8>, %arg2: !spirv.arm.tensor<1xi8>) -> !spirv.arm.tensor<1x2x32768x1xi8> {
    %0 = spirv.Tosa.AvgPool2D kernel = [3, 3], stride = [1, 2], pad = [0, 1, 0, 0], acc_type = <INT32>, %arg0, %arg1, %arg2 : !spirv.arm.tensor<1x3x65537x1xi8>, !spirv.arm.tensor<1xi8>, !spirv.arm.tensor<1xi8> -> !spirv.arm.tensor<1x2x32768x1xi8>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<1x2x32768x1xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<1x3x65537x1xi8>, !spirv.arm.tensor<1xi8>, !spirv.arm.tensor<1xi8>) -> !spirv.arm.tensor<1x2x32768x1xi8>, sym_name = "g"}> ({
  ^bb0(%arg0: !spirv.arm.tensor<1x3x65537x1xi8>, %arg1: !spirv.arm.tensor<1xi8>, %arg2: !spirv.arm.tensor<1xi8>):
    %0 = "spirv.Tosa.AvgPool2D"(%arg0, %arg1, %arg2) <{acc_type = #spirv.tosa_ext_acc_type<INT32>, kernel = dense<3> : !spirv.arm.tensor<2xi32>, pad = dense<[0, 1, 0, 0]> : !spirv.arm.tensor<4xi32>, stride = dense<[1, 2]> : !spirv.arm.tensor<2xi32>}> : (!spirv.arm.tensor<1x3x65537x1xi8>, !spirv.arm.tensor<1xi8>, !spirv.arm.tensor<1xi8>) -> !spirv.arm.tensor<1x2x32768x1xi8>
    "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<1x2x32768x1xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
