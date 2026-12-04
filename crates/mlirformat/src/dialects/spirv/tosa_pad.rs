#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.Pad`: Pads a tensor with value specified.
///
/// Pads a tensor along the borders of each dimension with a supplied value.
/// Returns a new tensor with the padding included. The pad_const value includes
/// the zero point if the tensor uses a zero point.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_pad
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_pad
///
/// #### Example:
/// ```mlir
/// %2 = spirv.Tosa.Pad %input1, %padding, %pad_const : !spirv.arm.tensor<4x7xi8>, !spirv.arm.tensor<4xi32>, !spirv.arm.tensor<1xi8> -> !spirv.arm.tensor<21x19xi8>
/// %2 = spirv.Tosa.Pad %input1, %padding, %pad_const : !spirv.arm.tensor<2x9x2x3xf32>, !spirv.arm.tensor<8xi32>, !spirv.arm.tensor<1xf32> -> !spirv.arm.tensor<4x9x4x4xf32>
/// ```
///
/// For the first example, `%padding = [8, 9, 6, 6]` pads dimension 0 by 8
/// before and 9 after, and dimension 1 by 6 on both sides.
#[mlir::op(
    "spirv.Tosa.Pad",
    format = "$input1 `,` $padding `,` $pad_const attr-dict `:` qualified(type($input1)) `,` qualified(type($padding)) `,` qualified(type($pad_const)) `->` qualified(type($output))",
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
        "padding" = Tp::And(&[
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                1
            )
        ]),
        "pad_const" = Tp::And(&[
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
        "all of {input1, pad_const, output} have same element type" = Same(
            What::Elem,
            &[
                "input1",
                "pad_const",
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
pub struct TosaPadOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(padding_ty)]
    pub padding: ValueId,
    #[slot(pad_const_ty)]
    pub pad_const: ValueId,
    pub input1_ty: Type<'a>,
    pub padding_ty: Type<'a>,
    pub pad_const_ty: Type<'a>,
    pub output: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tosa_pad_doc {
            input: r#"spirv.ARM.Graph @g(%input1: !spirv.arm.tensor<4x7xi8>, %padding: !spirv.arm.tensor<4xi32>, %pad_const: !spirv.arm.tensor<1xi8>) -> !spirv.arm.tensor<21x19xi8> {
  %2 = spirv.Tosa.Pad %input1, %padding, %pad_const : !spirv.arm.tensor<4x7xi8>, !spirv.arm.tensor<4xi32>, !spirv.arm.tensor<1xi8> -> !spirv.arm.tensor<21x19xi8>
  spirv.ARM.GraphOutputs %2 : !spirv.arm.tensor<21x19xi8>
}
"#,
            custom: r#"module {
  spirv.ARM.Graph @g(%arg0: !spirv.arm.tensor<4x7xi8>, %arg1: !spirv.arm.tensor<4xi32>, %arg2: !spirv.arm.tensor<1xi8>) -> !spirv.arm.tensor<21x19xi8> {
    %0 = spirv.Tosa.Pad %arg0, %arg1, %arg2 : !spirv.arm.tensor<4x7xi8>, !spirv.arm.tensor<4xi32>, !spirv.arm.tensor<1xi8> -> !spirv.arm.tensor<21x19xi8>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<21x19xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<4x7xi8>, !spirv.arm.tensor<4xi32>, !spirv.arm.tensor<1xi8>) -> !spirv.arm.tensor<21x19xi8>, sym_name = "g"}> ({
  ^bb0(%arg0: !spirv.arm.tensor<4x7xi8>, %arg1: !spirv.arm.tensor<4xi32>, %arg2: !spirv.arm.tensor<1xi8>):
    %0 = "spirv.Tosa.Pad"(%arg0, %arg1, %arg2) : (!spirv.arm.tensor<4x7xi8>, !spirv.arm.tensor<4xi32>, !spirv.arm.tensor<1xi8>) -> !spirv.arm.tensor<21x19xi8>
    "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<21x19xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
