#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.Tile`: Tile operator.
///
/// Replicates input1 multiples times along each dimension.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_tile
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_tile
///
/// #### Example:
/// ```mlir
/// %1 = spirv.Tosa.Tile %input1, %multiples : !spirv.arm.tensor<10x28x21xi16>, !spirv.arm.tensor<3xi32> -> !spirv.arm.tensor<10x28x63xi16>
/// %1 = spirv.Tosa.Tile %input1, %multiples : !spirv.arm.tensor<31x19x5xf16>, !spirv.arm.tensor<3xi32> -> !spirv.arm.tensor<62x57x10xf16>
/// ```
///
/// For `%multiples = [1, 1, 3]`, the first two dimensions will be tiled once,
/// while the third will be tiled 3 times.
#[mlir::op(
    "spirv.Tosa.Tile",
    format = "$input1 `,` $multiples attr-dict `:` qualified(type($input1)) `,` qualified(type($multiples)) `->` qualified(type($output))",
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
        "multiples" = Tp::And(&[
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
pub struct TosaTileOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(multiples_ty)]
    pub multiples: ValueId,
    pub input1_ty: Type<'a>,
    pub multiples_ty: Type<'a>,
    pub output: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tosa_tile_doc {
            input: r#"spirv.ARM.Graph @g(%input1: !spirv.arm.tensor<10x28x21xi16>, %multiples: !spirv.arm.tensor<3xi32>) -> !spirv.arm.tensor<10x28x63xi16> {
  %1 = spirv.Tosa.Tile %input1, %multiples : !spirv.arm.tensor<10x28x21xi16>, !spirv.arm.tensor<3xi32> -> !spirv.arm.tensor<10x28x63xi16>
  spirv.ARM.GraphOutputs %1 : !spirv.arm.tensor<10x28x63xi16>
}
"#,
            custom: r#"module {
  spirv.ARM.Graph @g(%arg0: !spirv.arm.tensor<10x28x21xi16>, %arg1: !spirv.arm.tensor<3xi32>) -> !spirv.arm.tensor<10x28x63xi16> {
    %0 = spirv.Tosa.Tile %arg0, %arg1 : !spirv.arm.tensor<10x28x21xi16>, !spirv.arm.tensor<3xi32> -> !spirv.arm.tensor<10x28x63xi16>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<10x28x63xi16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<10x28x21xi16>, !spirv.arm.tensor<3xi32>) -> !spirv.arm.tensor<10x28x63xi16>, sym_name = "g"}> ({
  ^bb0(%arg0: !spirv.arm.tensor<10x28x21xi16>, %arg1: !spirv.arm.tensor<3xi32>):
    %0 = "spirv.Tosa.Tile"(%arg0, %arg1) : (!spirv.arm.tensor<10x28x21xi16>, !spirv.arm.tensor<3xi32>) -> !spirv.arm.tensor<10x28x63xi16>
    "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<10x28x63xi16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
