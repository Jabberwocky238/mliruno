#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.Reshape`: Reshape operator.
///
/// Returns a tensor with the same type/values as the input, with a new shape
/// specified by the shape argument. Reshape may operate on tensors of any rank.
/// No data conversion happens during a reshape operation.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_reshape
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_reshape
///
/// #### Example:
/// ```mlir
/// %1 = spirv.Tosa.Reshape %input1, %shape : !spirv.arm.tensor<25x6x29x35xi16>, !spirv.arm.tensor<4xi32> -> !spirv.arm.tensor<125x6x7x29xi16>
/// %1 = spirv.Tosa.Reshape %input1, %shape : !spirv.arm.tensor<1x2x7x2xf32>, !spirv.arm.tensor<3xi32> -> !spirv.arm.tensor<2x1x14xf32>
/// ```
#[mlir::op(
    "spirv.Tosa.Reshape",
    format = "$input1 `,` $shape attr-dict `:` qualified(type($input1)) `,` qualified(type($shape)) `->` qualified(type($output))",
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
        "shape" = Tp::And(&[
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
    matches("all of {input1, output} have same element type" = Same(
        What::Elem,
        &[
            "input1",
            "output"
        ]
    ))
)]
pub struct TosaReshapeOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(shape_ty)]
    pub shape: ValueId,
    pub input1_ty: Type<'a>,
    pub shape_ty: Type<'a>,
    pub output: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tosa_reshape_doc {
            input: r#"spirv.ARM.Graph @g(%input1: !spirv.arm.tensor<25x6x29x35xi16>, %shape: !spirv.arm.tensor<4xi32>) -> !spirv.arm.tensor<125x6x7x29xi16> {
  %1 = spirv.Tosa.Reshape %input1, %shape : !spirv.arm.tensor<25x6x29x35xi16>, !spirv.arm.tensor<4xi32> -> !spirv.arm.tensor<125x6x7x29xi16>
  spirv.ARM.GraphOutputs %1 : !spirv.arm.tensor<125x6x7x29xi16>
}
"#,
            custom: r#"module {
  spirv.ARM.Graph @g(%arg0: !spirv.arm.tensor<25x6x29x35xi16>, %arg1: !spirv.arm.tensor<4xi32>) -> !spirv.arm.tensor<125x6x7x29xi16> {
    %0 = spirv.Tosa.Reshape %arg0, %arg1 : !spirv.arm.tensor<25x6x29x35xi16>, !spirv.arm.tensor<4xi32> -> !spirv.arm.tensor<125x6x7x29xi16>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<125x6x7x29xi16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<25x6x29x35xi16>, !spirv.arm.tensor<4xi32>) -> !spirv.arm.tensor<125x6x7x29xi16>, sym_name = "g"}> ({
  ^bb0(%arg0: !spirv.arm.tensor<25x6x29x35xi16>, %arg1: !spirv.arm.tensor<4xi32>):
    %0 = "spirv.Tosa.Reshape"(%arg0, %arg1) : (!spirv.arm.tensor<25x6x29x35xi16>, !spirv.arm.tensor<4xi32>) -> !spirv.arm.tensor<125x6x7x29xi16>
    "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<125x6x7x29xi16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
