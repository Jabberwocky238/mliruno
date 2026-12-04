#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.Slice`: Slice operator.
///
/// Extracts a slice of input1, beginning at the start coordinates,
/// and extending for size elements in each direction.
/// No data conversion happens during a slice operation.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_slice
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_slice
///
/// #### Example:
/// ```mlir
/// %2 = spirv.Tosa.Slice %input1, %start, %size : !spirv.arm.tensor<32x19x41xi8>, !spirv.arm.tensor<3xi32>, !spirv.arm.tensor<3xi32> -> !spirv.arm.tensor<21x5x2xi8>
/// %2 = spirv.Tosa.Slice %input1, %start, %size : !spirv.arm.tensor<30x45x29xf32>, !spirv.arm.tensor<3xi32>, !spirv.arm.tensor<3xi32> -> !spirv.arm.tensor<5x12x11xf32>
/// ```
///
/// For the first example, `%start = [3, 10, 20]` and `%size = [21, 5, 2]`
/// extract `%input1[3:24, 10:15, 20:22]`.
#[mlir::op(
    "spirv.Tosa.Slice",
    format = "$input1 `,` $start `,` $size attr-dict `:` qualified(type($input1)) `,` qualified(type($start)) `,` qualified(type($size)) `->` qualified(type($output))",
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
        "start" = Tp::And(&[
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                1
            )
        ]),
        "size" = Tp::And(&[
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
pub struct TosaSliceOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(start_ty)]
    pub start: ValueId,
    #[slot(size_ty)]
    pub size: ValueId,
    pub input1_ty: Type<'a>,
    pub start_ty: Type<'a>,
    pub size_ty: Type<'a>,
    pub output: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tosa_slice_doc {
            input: r#"spirv.ARM.Graph @g(%input1: !spirv.arm.tensor<32x19x41xi8>, %start: !spirv.arm.tensor<3xi32>, %size: !spirv.arm.tensor<3xi32>) -> !spirv.arm.tensor<21x5x2xi8> {
  %2 = spirv.Tosa.Slice %input1, %start, %size : !spirv.arm.tensor<32x19x41xi8>, !spirv.arm.tensor<3xi32>, !spirv.arm.tensor<3xi32> -> !spirv.arm.tensor<21x5x2xi8>
  spirv.ARM.GraphOutputs %2 : !spirv.arm.tensor<21x5x2xi8>
}
"#,
            custom: r#"module {
  spirv.ARM.Graph @g(%arg0: !spirv.arm.tensor<32x19x41xi8>, %arg1: !spirv.arm.tensor<3xi32>, %arg2: !spirv.arm.tensor<3xi32>) -> !spirv.arm.tensor<21x5x2xi8> {
    %0 = spirv.Tosa.Slice %arg0, %arg1, %arg2 : !spirv.arm.tensor<32x19x41xi8>, !spirv.arm.tensor<3xi32>, !spirv.arm.tensor<3xi32> -> !spirv.arm.tensor<21x5x2xi8>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<21x5x2xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<32x19x41xi8>, !spirv.arm.tensor<3xi32>, !spirv.arm.tensor<3xi32>) -> !spirv.arm.tensor<21x5x2xi8>, sym_name = "g"}> ({
  ^bb0(%arg0: !spirv.arm.tensor<32x19x41xi8>, %arg1: !spirv.arm.tensor<3xi32>, %arg2: !spirv.arm.tensor<3xi32>):
    %0 = "spirv.Tosa.Slice"(%arg0, %arg1, %arg2) : (!spirv.arm.tensor<32x19x41xi8>, !spirv.arm.tensor<3xi32>, !spirv.arm.tensor<3xi32>) -> !spirv.arm.tensor<21x5x2xi8>
    "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<21x5x2xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
