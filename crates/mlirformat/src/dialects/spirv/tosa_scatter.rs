#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.Scatter`: Scatter operation.
///
/// The values_out tensor is set to the values_in tensor with data modified as
/// follows: data from the input tensor is inserted at the positions specified
/// by the indices tensor. In use cases that require multiple updates to the
/// same output position, these must be decomposed into multiple scatter
/// operations.  Undefined behaviour may occur if the specified indices are
/// out of range or duplicate indices are provided.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_scatter
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_scatter
///
/// #### Example:
/// ```mlir
/// %0 = spirv.Tosa.Scatter %values_in, %indices, %input1 : !spirv.arm.tensor<34x28x54xi32>, !spirv.arm.tensor<34x18xi32>, !spirv.arm.tensor<34x18x54xi32> -> !spirv.arm.tensor<34x28x54xi32>
/// %0 = spirv.Tosa.Scatter %values_in, %indices, %input1 : !spirv.arm.tensor<18x34x25xf16>, !spirv.arm.tensor<18x20xi32>, !spirv.arm.tensor<18x20x25xf16> -> !spirv.arm.tensor<18x34x25xf16>
/// ```
///
/// If a row of `%indices` is `[4, 9]`, the two subtensors from `%input1` are
/// written into slices 4 and 9 of `%values_in` for that batch.
#[mlir::op(
    "spirv.Tosa.Scatter",
    format = "$values_in `,` $indices `,` $input attr-dict `:` qualified(type($values_in)) `,` qualified(type($indices)) `,` qualified(type($input)) `->` qualified(type($values_out))",
    results(values_out),
    effects(),
    types(
        "values_in" = Tp::And(&[
            Tp::Dialect("spirv.arm.tensor"),
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                3
            ),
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
                Tp::Float(FloatKind::F16),
                Tp::Float(FloatKind::F32),
                Tp::Float(FloatKind::BF16),
                Tp::Float(FloatKind::F8E4M3FN),
                Tp::Float(FloatKind::F8E5M2)
            ]))
        ]),
        "indices" = Tp::And(&[
            Tp::Dialect("spirv.arm.tensor"),
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                2
            ),
            Tp::Elem(&Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ))
        ]),
        "input" = Tp::And(&[
            Tp::Dialect("spirv.arm.tensor"),
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                3
            ),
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
                Tp::Float(FloatKind::F16),
                Tp::Float(FloatKind::F32),
                Tp::Float(FloatKind::BF16),
                Tp::Float(FloatKind::F8E4M3FN),
                Tp::Float(FloatKind::F8E5M2)
            ]))
        ]),
        "values_out" = Tp::And(&[
            Tp::Dialect("spirv.arm.tensor"),
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                3
            ),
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
                Tp::Float(FloatKind::F16),
                Tp::Float(FloatKind::F32),
                Tp::Float(FloatKind::BF16),
                Tp::Float(FloatKind::F8E4M3FN),
                Tp::Float(FloatKind::F8E5M2)
            ]))
        ])
    ),
    matches(
        "all of {values_in, input, values_out} have same element type" = Same(
            What::Elem,
            &[
                "values_in",
                "input",
                "values_out"
            ]
        ),
        "all of {values_in, values_out} have same type" = Same(
            What::Type,
            &[
                "values_in",
                "values_out"
            ]
        )
    )
)]
pub struct TosaScatterOp<'a> {
    #[slot(values_out)]
    pub values_in: ValueId,
    #[slot(indices_ty)]
    pub indices: ValueId,
    #[slot(input_ty)]
    pub input: ValueId,
    pub indices_ty: Type<'a>,
    pub input_ty: Type<'a>,
    pub values_out: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tosa_scatter_doc {
            input: r#"spirv.ARM.Graph @g(%values_in: !spirv.arm.tensor<34x28x54xi32>, %indices: !spirv.arm.tensor<34x18xi32>, %input1: !spirv.arm.tensor<34x18x54xi32>) -> !spirv.arm.tensor<34x28x54xi32> {
  %0 = spirv.Tosa.Scatter %values_in, %indices, %input1 : !spirv.arm.tensor<34x28x54xi32>, !spirv.arm.tensor<34x18xi32>, !spirv.arm.tensor<34x18x54xi32> -> !spirv.arm.tensor<34x28x54xi32>
  spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<34x28x54xi32>
}
"#,
            custom: r#"module {
  spirv.ARM.Graph @g(%arg0: !spirv.arm.tensor<34x28x54xi32>, %arg1: !spirv.arm.tensor<34x18xi32>, %arg2: !spirv.arm.tensor<34x18x54xi32>) -> !spirv.arm.tensor<34x28x54xi32> {
    %0 = spirv.Tosa.Scatter %arg0, %arg1, %arg2 : !spirv.arm.tensor<34x28x54xi32>, !spirv.arm.tensor<34x18xi32>, !spirv.arm.tensor<34x18x54xi32> -> !spirv.arm.tensor<34x28x54xi32>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<34x28x54xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<34x28x54xi32>, !spirv.arm.tensor<34x18xi32>, !spirv.arm.tensor<34x18x54xi32>) -> !spirv.arm.tensor<34x28x54xi32>, sym_name = "g"}> ({
  ^bb0(%arg0: !spirv.arm.tensor<34x28x54xi32>, %arg1: !spirv.arm.tensor<34x18xi32>, %arg2: !spirv.arm.tensor<34x18x54xi32>):
    %0 = "spirv.Tosa.Scatter"(%arg0, %arg1, %arg2) : (!spirv.arm.tensor<34x28x54xi32>, !spirv.arm.tensor<34x18xi32>, !spirv.arm.tensor<34x18x54xi32>) -> !spirv.arm.tensor<34x28x54xi32>
    "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<34x28x54xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
