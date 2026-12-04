#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.Clz`: Count Leading Zero operator.
///
/// Elementwise Count Leading Zeros operation. Input and Output types must match.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_clz
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_clz
///
/// #### Example:
/// ```mlir
/// %0 = spirv.Tosa.Clz %input1 : !spirv.arm.tensor<14x10x7x5xi32> -> !spirv.arm.tensor<14x10x7x5xi32>
/// ```
#[mlir::op(
    "spirv.Tosa.Clz",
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
                Some(32),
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
                Some(32),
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
pub struct TosaClzOp<'a> {
    #[slot(output)]
    pub input1: ValueId,
    pub output: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tosa_clz_doc {
            input: r#"spirv.ARM.Graph @g(%input1: !spirv.arm.tensor<14x10x7x5xi32>) -> !spirv.arm.tensor<14x10x7x5xi32> {
  %0 = spirv.Tosa.Clz %input1 : !spirv.arm.tensor<14x10x7x5xi32> -> !spirv.arm.tensor<14x10x7x5xi32>
  spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<14x10x7x5xi32>
}
"#,
            custom: r#"module {
  spirv.ARM.Graph @g(%arg0: !spirv.arm.tensor<14x10x7x5xi32>) -> !spirv.arm.tensor<14x10x7x5xi32> {
    %0 = spirv.Tosa.Clz %arg0 : !spirv.arm.tensor<14x10x7x5xi32> -> !spirv.arm.tensor<14x10x7x5xi32>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<14x10x7x5xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<14x10x7x5xi32>) -> !spirv.arm.tensor<14x10x7x5xi32>, sym_name = "g"}> ({
  ^bb0(%arg0: !spirv.arm.tensor<14x10x7x5xi32>):
    %0 = "spirv.Tosa.Clz"(%arg0) : (!spirv.arm.tensor<14x10x7x5xi32>) -> !spirv.arm.tensor<14x10x7x5xi32>
    "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<14x10x7x5xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
