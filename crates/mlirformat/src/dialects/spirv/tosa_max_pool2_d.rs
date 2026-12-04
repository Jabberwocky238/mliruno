#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.MaxPool2D`: Performs max pooling on the input.
///
/// Performs a max pooling over the given input tensor. A sliding window of
/// size given by <kernel size> is passed over the input tensor, with the
/// maximum value being placed in the output tensor.
/// NaN Propagation Mode is ignored for inputs using integer element types.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_max_pool2d
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_max_pool2d
///
/// #### Example:
/// ```mlir
/// %4 = spirv.Tosa.MaxPool2D kernel = [3, 2], stride = [1, 2], pad = [1, 0, 0, 1], nan_mode = <Propagate>, %input : !spirv.arm.tensor<1x3x65537x1xi8> -> !spirv.arm.tensor<1x2x32769x1xi8>
/// %4 = spirv.Tosa.MaxPool2D kernel = [3, 2], stride = [2, 2], pad = [1, 0, 1, 1], nan_mode = <Propagate>, %input : !spirv.arm.tensor<1x6x65536x1xf32> -> !spirv.arm.tensor<1x3x32769x1xf32>
/// ```
///
/// Generic form only (directive `custom<SPIRV_I32_1DArmTensor>`).
#[mlir::op(
    "spirv.Tosa.MaxPool2D",
    format = "`kernel` `=` custom<SPIRV_I32_1DArmTensor>($kernel) `,` `stride` `=` custom<SPIRV_I32_1DArmTensor>($stride) `,` `pad` `=` custom<SPIRV_I32_1DArmTensor>($pad) `,` `nan_mode` `=` $nan_mode `,` $input attr-dict `:` type($input) `->` type($output)",
    results(output),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("nan_mode" = C::DialectCases(
        "spirv.tosa_ext_nan_propagation_mode_type",
        Pick::OneOf(&[
            "Propagate",
            "Ignore"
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
    matches("all of {input, output} have same element type" = Same(
        What::Elem,
        &[
            "input",
            "output"
        ]
    ))
)]
pub struct TosaMaxPool2DOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub kernel: Attribute<'a>,
    pub stride: Attribute<'a>,
    pub pad: Attribute<'a>,
    #[attr(dialect = "spirv.tosa_ext_nan_propagation_mode_type")]
    pub nan_mode: Attribute<'a>,
    pub input_ty: Type<'a>,
    pub output: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tosa_maxpool2d_doc {
            input: r#"spirv.ARM.Graph @g(%input: !spirv.arm.tensor<1x3x65537x1xi8>) -> !spirv.arm.tensor<1x2x32769x1xi8> {
  %4 = spirv.Tosa.MaxPool2D kernel = [3, 2], stride = [1, 2], pad = [1, 0, 0, 1], nan_mode = <Propagate>, %input : !spirv.arm.tensor<1x3x65537x1xi8> -> !spirv.arm.tensor<1x2x32769x1xi8>
  spirv.ARM.GraphOutputs %4 : !spirv.arm.tensor<1x2x32769x1xi8>
}
"#,
            custom: r#"module {
  spirv.ARM.Graph @g(%arg0: !spirv.arm.tensor<1x3x65537x1xi8>) -> !spirv.arm.tensor<1x2x32769x1xi8> {
    %0 = spirv.Tosa.MaxPool2D kernel = [3, 2], stride = [1, 2], pad = [1, 0, 0, 1], nan_mode = <Propagate>, %arg0 : !spirv.arm.tensor<1x3x65537x1xi8> -> !spirv.arm.tensor<1x2x32769x1xi8>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<1x2x32769x1xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<1x3x65537x1xi8>) -> !spirv.arm.tensor<1x2x32769x1xi8>, sym_name = "g"}> ({
  ^bb0(%arg0: !spirv.arm.tensor<1x3x65537x1xi8>):
    %0 = "spirv.Tosa.MaxPool2D"(%arg0) <{kernel = dense<[3, 2]> : !spirv.arm.tensor<2xi32>, nan_mode = #spirv.tosa_ext_nan_propagation_mode_type<Propagate>, pad = dense<[1, 0, 0, 1]> : !spirv.arm.tensor<4xi32>, stride = dense<[1, 2]> : !spirv.arm.tensor<2xi32>}> : (!spirv.arm.tensor<1x3x65537x1xi8>) -> !spirv.arm.tensor<1x2x32769x1xi8>
    "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<1x2x32769x1xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
