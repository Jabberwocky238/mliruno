#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.Transpose`: Transpose operator.
///
/// Permutes the dimensions of the input tensor input1 based on the perms
/// argument. Each value in the perms list must be a valid dimension of the
/// input tensor and may not be repeated.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_transpose
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_transpose
///
/// #### Example:
/// ```mlir
/// %1 = spirv.Tosa.Transpose perms = [2, 0, 1, 3], %input1 : !spirv.arm.tensor<14x28x1x61xi16> -> !spirv.arm.tensor<1x14x28x61xi16>
/// %1 = spirv.Tosa.Transpose perms = [2, 0, 1], %input1 : !spirv.arm.tensor<42x22x49xi1> -> !spirv.arm.tensor<49x42x22xi1>
/// ```
///
/// Generic form only (directive `custom<SPIRV_I32_1DArmTensor>`).
#[mlir::op(
    "spirv.Tosa.Transpose",
    format = "`perms` `=` custom<SPIRV_I32_1DArmTensor>($perms) `,` $input1 attr-dict `:` type($input1) `->` type($output)",
    results(output),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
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
                    Some(1),
                    Some(Sign::Signless)
                ),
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
                Tp::Float(FloatKind::BF16),
                Tp::Float(FloatKind::F8E4M3FN),
                Tp::Float(FloatKind::F8E5M2)
            ]))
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
                    Some(1),
                    Some(Sign::Signless)
                ),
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
                Tp::Float(FloatKind::BF16),
                Tp::Float(FloatKind::F8E4M3FN),
                Tp::Float(FloatKind::F8E5M2)
            ]))
        ])
    ),
    matches(
        "all of {input1, output} have same element type" = Same(
            What::Elem,
            &[
                "input1",
                "output"
            ]
        ),
        "all of {input1, output} have same rank" = Same(
            What::Rank,
            &[
                "input1",
                "output"
            ]
        )
    )
)]
pub struct TosaTransposeOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    pub perms: Attribute<'a>,
    pub input1_ty: Type<'a>,
    pub output: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tosa_transpose_doc {
            input: r#"spirv.ARM.Graph @g(%input1: !spirv.arm.tensor<14x28x1x61xi16>) -> !spirv.arm.tensor<1x14x28x61xi16> {
  %1 = spirv.Tosa.Transpose perms = [2, 0, 1, 3], %input1 : !spirv.arm.tensor<14x28x1x61xi16> -> !spirv.arm.tensor<1x14x28x61xi16>
  spirv.ARM.GraphOutputs %1 : !spirv.arm.tensor<1x14x28x61xi16>
}
"#,
            custom: r#"module {
  spirv.ARM.Graph @g(%arg0: !spirv.arm.tensor<14x28x1x61xi16>) -> !spirv.arm.tensor<1x14x28x61xi16> {
    %0 = spirv.Tosa.Transpose perms = [2, 0, 1, 3], %arg0 : !spirv.arm.tensor<14x28x1x61xi16> -> !spirv.arm.tensor<1x14x28x61xi16>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<1x14x28x61xi16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<14x28x1x61xi16>) -> !spirv.arm.tensor<1x14x28x61xi16>, sym_name = "g"}> ({
  ^bb0(%arg0: !spirv.arm.tensor<14x28x1x61xi16>):
    %0 = "spirv.Tosa.Transpose"(%arg0) <{perms = dense<[2, 0, 1, 3]> : !spirv.arm.tensor<4xi32>}> : (!spirv.arm.tensor<14x28x1x61xi16>) -> !spirv.arm.tensor<1x14x28x61xi16>
    "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<1x14x28x61xi16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
