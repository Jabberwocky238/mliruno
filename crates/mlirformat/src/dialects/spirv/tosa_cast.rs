#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.Cast`: Cast operation.
///
/// Casts a tensor from one data type to another.
///
/// Valid casting combinations are defined in the following table:
///
/// | From    | To      |
/// |---------|---------|
/// | float16 | float32 |
/// | float16 | int16   |
/// | float16 | int32   |
/// | float16 | int8    |
/// | float32 | float16 |
/// | float32 | int16   |
/// | float32 | int32   |
/// | float32 | int8    |
/// | int16   | float16 |
/// | int16   | float32 |
/// | int32   | float16 |
/// | int32   | float32 |
/// | int8    | float16 |
/// | int8    | float32 |
/// | Boolean | int16   |
/// | Boolean | int32   |
/// | Boolean | int8    |
/// | int16   | Boolean |
/// | int16   | int32   |
/// | int16   | int8    |
/// | int32   | Boolean |
/// | int32   | int16   |
/// | int32   | int8    |
/// | int8    | Boolean |
/// | int8    | int16   |
/// | int8    | int32   |
/// | bf16    | float32 |
/// | bf16    | int16   |
/// | bf16    | int32   |
/// | bf16    | int8    |
/// | float32 | bf16    |
/// | int16   | bf16    |
/// | int32   | bf16    |
/// | int8    | bf16    |
/// | bf16    | fp8e4m3 |
/// | fp8e4m3 | bf16    |
/// | bf16    | fp8e5m2 |
/// | fp8e5m2 | bf16    |
/// | float16 | fp8e4m3 |
/// | float32 | fp8e4m3 |
/// | fp8e4m3 | float16 |
/// | fp8e4m3 | float32 |
/// | float16 | fp8e5m2 |
/// | float32 | fp8e5m2 |
/// | fp8e5m2 | float16 |
/// | fp8e5m2 | float32 |
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_cast
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_cast
///
/// #### Example:
/// ```mlir
/// %0 = spirv.Tosa.Cast %input : !spirv.arm.tensor<1x65538x1x2xi8> -> !spirv.arm.tensor<1x65538x1x2xi32>
/// %0 = spirv.Tosa.Cast %input : !spirv.arm.tensor<11x5x14x4xf32> -> !spirv.arm.tensor<11x5x14x4xf16>
/// ```
#[mlir::op(
    "spirv.Tosa.Cast",
    format = "$input attr-dict `:` qualified(type($input)) `->` qualified(type($output))",
    results(output),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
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
                Tp::Int(
                    Some(1),
                    Some(Sign::Signless)
                ),
                Tp::Float(FloatKind::F16),
                Tp::Float(FloatKind::F32),
                Tp::Float(FloatKind::BF16),
                Tp::Float(FloatKind::F8E4M3FN),
                Tp::Float(FloatKind::F8E5M2)
            ]))
        ])
    ),
    matches("all of {input, output} have same shape" = Same(
        What::Shape,
        &[
            "input",
            "output"
        ]
    ))
)]
pub struct TosaCastOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub input_ty: Type<'a>,
    pub output: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tosa_cast_doc {
            input: r#"spirv.ARM.Graph @g(%input: !spirv.arm.tensor<1x65538x1x2xi8>) -> !spirv.arm.tensor<1x65538x1x2xi32> {
  %0 = spirv.Tosa.Cast %input : !spirv.arm.tensor<1x65538x1x2xi8> -> !spirv.arm.tensor<1x65538x1x2xi32>
  spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<1x65538x1x2xi32>
}
"#,
            custom: r#"module {
  spirv.ARM.Graph @g(%arg0: !spirv.arm.tensor<1x65538x1x2xi8>) -> !spirv.arm.tensor<1x65538x1x2xi32> {
    %0 = spirv.Tosa.Cast %arg0 : !spirv.arm.tensor<1x65538x1x2xi8> -> !spirv.arm.tensor<1x65538x1x2xi32>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<1x65538x1x2xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<1x65538x1x2xi8>) -> !spirv.arm.tensor<1x65538x1x2xi32>, sym_name = "g"}> ({
  ^bb0(%arg0: !spirv.arm.tensor<1x65538x1x2xi8>):
    %0 = "spirv.Tosa.Cast"(%arg0) : (!spirv.arm.tensor<1x65538x1x2xi8>) -> !spirv.arm.tensor<1x65538x1x2xi32>
    "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<1x65538x1x2xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
