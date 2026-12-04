#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.LogicalNot`: Logical NOT operator.
///
/// Elementwise Logical NOT of input. Input and Output types must match.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_logical_not
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_logical_not
///
/// #### Example:
/// ```mlir
/// %0 = spirv.Tosa.LogicalNot %input1 : !spirv.arm.tensor<54x26x10xi1> -> !spirv.arm.tensor<54x26x10xi1>
/// ```
#[mlir::op(
    "spirv.Tosa.LogicalNot",
    format = "$input1 attr-dict `:` qualified(type($input1)) `->` qualified(type($output))",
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
            Tp::Elem(&Tp::Int(
                Some(1),
                Some(Sign::Signless)
            ))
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
            Tp::Elem(&Tp::Int(
                Some(1),
                Some(Sign::Signless)
            ))
        ])
    ),
    matches("all of {input1, output} have same type" = Same(
        What::Type,
        &[
            "input1",
            "output"
        ]
    ))
)]
pub struct TosaLogicalNotOp<'a> {
    #[slot(output)]
    pub input1: ValueId,
    pub output: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tosa_logicalnot_doc {
            input: r#"spirv.ARM.Graph @g(%input1: !spirv.arm.tensor<54x26x10xi1>) -> !spirv.arm.tensor<54x26x10xi1> {
  %0 = spirv.Tosa.LogicalNot %input1 : !spirv.arm.tensor<54x26x10xi1> -> !spirv.arm.tensor<54x26x10xi1>
  spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<54x26x10xi1>
}
"#,
            custom: r#"module {
  spirv.ARM.Graph @g(%arg0: !spirv.arm.tensor<54x26x10xi1>) -> !spirv.arm.tensor<54x26x10xi1> {
    %0 = spirv.Tosa.LogicalNot %arg0 : !spirv.arm.tensor<54x26x10xi1> -> !spirv.arm.tensor<54x26x10xi1>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<54x26x10xi1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<54x26x10xi1>) -> !spirv.arm.tensor<54x26x10xi1>, sym_name = "g"}> ({
  ^bb0(%arg0: !spirv.arm.tensor<54x26x10xi1>):
    %0 = "spirv.Tosa.LogicalNot"(%arg0) : (!spirv.arm.tensor<54x26x10xi1>) -> !spirv.arm.tensor<54x26x10xi1>
    "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<54x26x10xi1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
