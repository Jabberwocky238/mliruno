#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.ReduceSum`: Reduce Sum operator.
///
/// Reduces a tensor along the given axis by computing the Sum of the axis.
/// Integer element types are always interpreted as signed. The behavior is
/// undefined if the integer addition overflows or underflows the signed
/// integer range.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_reduce_sum
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_reduce_sum
///
/// #### Example:
/// ```mlir
/// %1 = spirv.Tosa.ReduceSum axis = 1, %input1 : !spirv.arm.tensor<20x24x22xi32> -> !spirv.arm.tensor<20x1x22xi32>
/// %1 = spirv.Tosa.ReduceSum axis = 1, %input1 : !spirv.arm.tensor<32x32x33xf32> -> !spirv.arm.tensor<32x1x33xf32>
/// ```
#[mlir::op(
    "spirv.Tosa.ReduceSum",
    format = "`axis` `=` $axis `,` $input attr-dict `:` qualified(type($input)) `->` qualified(type($output))",
    results(output),
    effects(),
    types(
        "input" = Tp::And(&[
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
                    Some(32),
                    Some(Sign::Signless)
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
                    Some(32),
                    Some(Sign::Signless)
                ),
                Tp::Float(FloatKind::F16),
                Tp::Float(FloatKind::F32),
                Tp::Float(FloatKind::BF16)
            ]))
        ])
    ),
    matches(
        "all of {input, output} have same element type" = Same(
            What::Elem,
            &[
                "input",
                "output"
            ]
        ),
        "all of {input, output} have same rank" = Same(
            What::Rank,
            &[
                "input",
                "output"
            ]
        )
    )
)]
pub struct TosaReduceSumOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[attr(int = "i32")]
    pub axis: Attribute<'a>,
    pub input_ty: Type<'a>,
    pub output: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tosa_reducesum_doc {
            input: r#"spirv.ARM.Graph @g(%input1: !spirv.arm.tensor<20x24x22xi32>) -> !spirv.arm.tensor<20x1x22xi32> {
  %1 = spirv.Tosa.ReduceSum axis = 1, %input1 : !spirv.arm.tensor<20x24x22xi32> -> !spirv.arm.tensor<20x1x22xi32>
  spirv.ARM.GraphOutputs %1 : !spirv.arm.tensor<20x1x22xi32>
}
"#,
            custom: r#"module {
  spirv.ARM.Graph @g(%arg0: !spirv.arm.tensor<20x24x22xi32>) -> !spirv.arm.tensor<20x1x22xi32> {
    %0 = spirv.Tosa.ReduceSum axis = 1, %arg0 : !spirv.arm.tensor<20x24x22xi32> -> !spirv.arm.tensor<20x1x22xi32>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<20x1x22xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<20x24x22xi32>) -> !spirv.arm.tensor<20x1x22xi32>, sym_name = "g"}> ({
  ^bb0(%arg0: !spirv.arm.tensor<20x24x22xi32>):
    %0 = "spirv.Tosa.ReduceSum"(%arg0) <{axis = 1 : i32}> : (!spirv.arm.tensor<20x24x22xi32>) -> !spirv.arm.tensor<20x1x22xi32>
    "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<20x1x22xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
