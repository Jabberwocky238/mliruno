#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.Gather`: Gather operation.
///
/// Generate a tensor for which each element in the output is a subtensor of the
/// values tensor based on the indices. Undefined behaviour may occur if the
/// specified indices are out of range.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_gather
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_gather
///
/// #### Example:
/// ```mlir
/// %0 = spirv.Tosa.Gather %values, %indices : !spirv.arm.tensor<31x11x45xi32>, !spirv.arm.tensor<31x15xi32> -> !spirv.arm.tensor<31x15x45xi32>
/// %0 = spirv.Tosa.Gather %values, %indices : !spirv.arm.tensor<59x61x19xf32>, !spirv.arm.tensor<59x65xi32> -> !spirv.arm.tensor<59x65x19xf32>
/// ```
///
/// If a row of `%indices` is `[4, 4, 0]`, the corresponding output row copies
/// slices 4, 4, and 0 from the matching batch of `%values`.
#[mlir::op(
    "spirv.Tosa.Gather",
    format = "$values `,` $indices attr-dict `:` qualified(type($values)) `,` qualified(type($indices)) `->` qualified(type($output))",
    results(output),
    effects(),
    types(
        "values" = Tp::And(&[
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
        "output" = Tp::And(&[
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
    matches("all of {values, output} have same element type" = Same(
        What::Elem,
        &[
            "values",
            "output"
        ]
    ))
)]
pub struct TosaGatherOp<'a> {
    #[slot(values_ty)]
    pub values: ValueId,
    #[slot(indices_ty)]
    pub indices: ValueId,
    pub values_ty: Type<'a>,
    pub indices_ty: Type<'a>,
    pub output: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tosa_gather_doc {
            input: r#"spirv.ARM.Graph @g(%values: !spirv.arm.tensor<31x11x45xi32>, %indices: !spirv.arm.tensor<31x15xi32>) -> !spirv.arm.tensor<31x15x45xi32> {
  %0 = spirv.Tosa.Gather %values, %indices : !spirv.arm.tensor<31x11x45xi32>, !spirv.arm.tensor<31x15xi32> -> !spirv.arm.tensor<31x15x45xi32>
  spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<31x15x45xi32>
}
"#,
            custom: r#"module {
  spirv.ARM.Graph @g(%arg0: !spirv.arm.tensor<31x11x45xi32>, %arg1: !spirv.arm.tensor<31x15xi32>) -> !spirv.arm.tensor<31x15x45xi32> {
    %0 = spirv.Tosa.Gather %arg0, %arg1 : !spirv.arm.tensor<31x11x45xi32>, !spirv.arm.tensor<31x15xi32> -> !spirv.arm.tensor<31x15x45xi32>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<31x15x45xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<31x11x45xi32>, !spirv.arm.tensor<31x15xi32>) -> !spirv.arm.tensor<31x15x45xi32>, sym_name = "g"}> ({
  ^bb0(%arg0: !spirv.arm.tensor<31x11x45xi32>, %arg1: !spirv.arm.tensor<31x15xi32>):
    %0 = "spirv.Tosa.Gather"(%arg0, %arg1) : (!spirv.arm.tensor<31x11x45xi32>, !spirv.arm.tensor<31x15xi32>) -> !spirv.arm.tensor<31x15x45xi32>
    "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<31x15x45xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
