#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.Select`: Select operator.
///
/// Elementwise Select of the output based on a condition.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_select
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_select
///
/// #### Example:
/// ```mlir
/// %0 = spirv.Tosa.Select %cond, %trueVal, %falseVal : !spirv.arm.tensor<4x1x4x5xi1>, !spirv.arm.tensor<4x6x4x5xi8>, !spirv.arm.tensor<4x6x4x5xi8> -> !spirv.arm.tensor<4x6x4x5xi8>
/// %0 = spirv.Tosa.Select %cond, %trueVal, %falseVal : !spirv.arm.tensor<9x2x15x8xi1>, !spirv.arm.tensor<9x2x15x8xf16>, !spirv.arm.tensor<9x1x15x8xf16> -> !spirv.arm.tensor<9x2x15x8xf16>
/// ```
#[mlir::op(
    "spirv.Tosa.Select",
    format = "$condition `,` $true_value `,` $false_value attr-dict `:` qualified(type($condition)) `,` qualified(type($true_value)) `,` qualified(type($false_value)) `->` qualified(type($output))",
    results(output),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types(
        "condition" = Tp::And(&[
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
            Tp::Elem(&Tp::Int(
                Some(1),
                Some(Sign::Signless)
            ))
        ]),
        "true_value" = Tp::And(&[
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
                Tp::Float(FloatKind::BF16)
            ]))
        ]),
        "false_value" = Tp::And(&[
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
                Tp::Float(FloatKind::BF16)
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
                Tp::Float(FloatKind::BF16)
            ]))
        ])
    ),
    matches(
        "all of {true_value, false_value, output} have same element type" = Same(
            What::Elem,
            &[
                "true_value",
                "false_value",
                "output"
            ]
        ),
        "all of {condition, true_value, false_value, output} have same rank" = Same(
            What::Rank,
            &[
                "condition",
                "true_value",
                "false_value",
                "output"
            ]
        )
    )
)]
pub struct TosaSelectOp<'a> {
    #[slot(condition_ty)]
    pub condition: ValueId,
    #[slot(true_value_ty)]
    pub true_value: ValueId,
    #[slot(false_value_ty)]
    pub false_value: ValueId,
    pub condition_ty: Type<'a>,
    pub true_value_ty: Type<'a>,
    pub false_value_ty: Type<'a>,
    pub output: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tosa_select_doc {
            input: r#"spirv.ARM.Graph @g(%cond: !spirv.arm.tensor<4x1x4x5xi1>, %trueVal: !spirv.arm.tensor<4x6x4x5xi8>, %falseVal: !spirv.arm.tensor<4x6x4x5xi8>) -> !spirv.arm.tensor<4x6x4x5xi8> {
  %0 = spirv.Tosa.Select %cond, %trueVal, %falseVal : !spirv.arm.tensor<4x1x4x5xi1>, !spirv.arm.tensor<4x6x4x5xi8>, !spirv.arm.tensor<4x6x4x5xi8> -> !spirv.arm.tensor<4x6x4x5xi8>
  spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<4x6x4x5xi8>
}
"#,
            custom: r#"module {
  spirv.ARM.Graph @g(%arg0: !spirv.arm.tensor<4x1x4x5xi1>, %arg1: !spirv.arm.tensor<4x6x4x5xi8>, %arg2: !spirv.arm.tensor<4x6x4x5xi8>) -> !spirv.arm.tensor<4x6x4x5xi8> {
    %0 = spirv.Tosa.Select %arg0, %arg1, %arg2 : !spirv.arm.tensor<4x1x4x5xi1>, !spirv.arm.tensor<4x6x4x5xi8>, !spirv.arm.tensor<4x6x4x5xi8> -> !spirv.arm.tensor<4x6x4x5xi8>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<4x6x4x5xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<4x1x4x5xi1>, !spirv.arm.tensor<4x6x4x5xi8>, !spirv.arm.tensor<4x6x4x5xi8>) -> !spirv.arm.tensor<4x6x4x5xi8>, sym_name = "g"}> ({
  ^bb0(%arg0: !spirv.arm.tensor<4x1x4x5xi1>, %arg1: !spirv.arm.tensor<4x6x4x5xi8>, %arg2: !spirv.arm.tensor<4x6x4x5xi8>):
    %0 = "spirv.Tosa.Select"(%arg0, %arg1, %arg2) : (!spirv.arm.tensor<4x1x4x5xi1>, !spirv.arm.tensor<4x6x4x5xi8>, !spirv.arm.tensor<4x6x4x5xi8>) -> !spirv.arm.tensor<4x6x4x5xi8>
    "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<4x6x4x5xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
