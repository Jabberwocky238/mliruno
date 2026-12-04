#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.Negate`: Negate operator.
///
/// Elementwise Negation operation. Input and Output types must match. Integer
/// element types are always interpreted as signed. The behaviour is undefined
/// if the input value is min_value<si32>.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_negate
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_negate
///
/// #### Example:
/// ```mlir
/// %2 = spirv.Tosa.Negate %input1, %input1_zp, %output_zp : !spirv.arm.tensor<3x1x65540x1xi8>, !spirv.arm.tensor<1xi8>, !spirv.arm.tensor<1xi8> -> !spirv.arm.tensor<3x1x65540x1xi8>
/// %2 = spirv.Tosa.Negate %input1, %input1_zp, %output_zp : !spirv.arm.tensor<2x7x15x13xf16>, !spirv.arm.tensor<1xf16>, !spirv.arm.tensor<1xf16> -> !spirv.arm.tensor<2x7x15x13xf16>
/// ```
#[mlir::op(
    "spirv.Tosa.Negate",
    format = "$input1 `,` $input1_zp `,` $output_zp attr-dict `:` qualified(type($input1)) `,` qualified(type($input1_zp)) `,` qualified(type($output_zp)) `->` qualified(type($output))",
    results(output),
    effects(),
    types(
        "input1" = Tp::And(&[
            Tp::Dialect("spirv.arm.tensor"),
            Tp::HasRank,
            Tp::Or(&[
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    2
                ),
                Tp::Rank(
                    Cmp::Eq,
                    3
                ),
                Tp::Rank(
                    Cmp::Eq,
                    4
                ),
                Tp::Rank(
                    Cmp::Eq,
                    5
                ),
                Tp::Rank(
                    Cmp::Eq,
                    6
                )
            ]),
            Tp::Elem(&Tp::Or(&[
                Tp::Int(
                    Some(8),
                    None
                ),
                Tp::Int(
                    Some(16),
                    None
                ),
                Tp::Int(
                    Some(32),
                    None
                ),
                Tp::Float(FloatKind::F16),
                Tp::Float(FloatKind::F32),
                Tp::Float(FloatKind::BF16)
            ]))
        ]),
        "input1_zp" = Tp::And(&[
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
            Tp::Or(&[
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    2
                ),
                Tp::Rank(
                    Cmp::Eq,
                    3
                ),
                Tp::Rank(
                    Cmp::Eq,
                    4
                ),
                Tp::Rank(
                    Cmp::Eq,
                    5
                ),
                Tp::Rank(
                    Cmp::Eq,
                    6
                )
            ]),
            Tp::Elem(&Tp::Or(&[
                Tp::Int(
                    Some(8),
                    None
                ),
                Tp::Int(
                    Some(16),
                    None
                ),
                Tp::Int(
                    Some(32),
                    None
                ),
                Tp::Float(FloatKind::F16),
                Tp::Float(FloatKind::F32),
                Tp::Float(FloatKind::BF16)
            ]))
        ])
    ),
    matches(
        "all of {input1, output, input1_zp, output_zp} have same element type" = Same(
            What::Elem,
            &[
                "input1",
                "output",
                "input1_zp",
                "output_zp"
            ]
        ),
        "all of {input1, output} have same type" = Same(
            What::Type,
            &[
                "input1",
                "output"
            ]
        )
    )
)]
pub struct TosaNegateOp<'a> {
    #[slot(output)]
    pub input1: ValueId,
    #[slot(input1_zp_ty)]
    pub input1_zp: ValueId,
    #[slot(output_zp_ty)]
    pub output_zp: ValueId,
    pub input1_zp_ty: Type<'a>,
    pub output_zp_ty: Type<'a>,
    pub output: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tosa_negate_doc {
            input: r#"spirv.ARM.Graph @g(%input1: !spirv.arm.tensor<3x1x65540x1xi8>, %input1_zp: !spirv.arm.tensor<1xi8>, %output_zp: !spirv.arm.tensor<1xi8>) -> !spirv.arm.tensor<3x1x65540x1xi8> {
  %2 = spirv.Tosa.Negate %input1, %input1_zp, %output_zp : !spirv.arm.tensor<3x1x65540x1xi8>, !spirv.arm.tensor<1xi8>, !spirv.arm.tensor<1xi8> -> !spirv.arm.tensor<3x1x65540x1xi8>
  spirv.ARM.GraphOutputs %2 : !spirv.arm.tensor<3x1x65540x1xi8>
}
"#,
            custom: r#"module {
  spirv.ARM.Graph @g(%arg0: !spirv.arm.tensor<3x1x65540x1xi8>, %arg1: !spirv.arm.tensor<1xi8>, %arg2: !spirv.arm.tensor<1xi8>) -> !spirv.arm.tensor<3x1x65540x1xi8> {
    %0 = spirv.Tosa.Negate %arg0, %arg1, %arg2 : !spirv.arm.tensor<3x1x65540x1xi8>, !spirv.arm.tensor<1xi8>, !spirv.arm.tensor<1xi8> -> !spirv.arm.tensor<3x1x65540x1xi8>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<3x1x65540x1xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<3x1x65540x1xi8>, !spirv.arm.tensor<1xi8>, !spirv.arm.tensor<1xi8>) -> !spirv.arm.tensor<3x1x65540x1xi8>, sym_name = "g"}> ({
  ^bb0(%arg0: !spirv.arm.tensor<3x1x65540x1xi8>, %arg1: !spirv.arm.tensor<1xi8>, %arg2: !spirv.arm.tensor<1xi8>):
    %0 = "spirv.Tosa.Negate"(%arg0, %arg1, %arg2) : (!spirv.arm.tensor<3x1x65540x1xi8>, !spirv.arm.tensor<1xi8>, !spirv.arm.tensor<1xi8>) -> !spirv.arm.tensor<3x1x65540x1xi8>
    "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<3x1x65540x1xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
