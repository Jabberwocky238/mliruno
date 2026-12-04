#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.ReduceProduct`: Reduce Product operator.
///
/// Reduces a tensor along the given axis by computing the Product of the axis.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_reduce_product
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_reduce_product
///
/// #### Example:
/// ```mlir
/// %1 = spirv.Tosa.ReduceProduct axis = 2, %input1 : !spirv.arm.tensor<2x16x25xf16> -> !spirv.arm.tensor<2x16x1xf16>
/// ```
#[mlir::op(
    "spirv.Tosa.ReduceProduct",
    format = "`axis` `=` $axis `,` $input attr-dict `:` qualified(type($input)) `->` qualified(type($output))",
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
pub struct TosaReduceProductOp<'a> {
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
        accept tosa_reduceproduct_doc {
            input: r#"spirv.ARM.Graph @g(%input1: !spirv.arm.tensor<2x16x25xf16>) -> !spirv.arm.tensor<2x16x1xf16> {
  %1 = spirv.Tosa.ReduceProduct axis = 2, %input1 : !spirv.arm.tensor<2x16x25xf16> -> !spirv.arm.tensor<2x16x1xf16>
  spirv.ARM.GraphOutputs %1 : !spirv.arm.tensor<2x16x1xf16>
}
"#,
            custom: r#"module {
  spirv.ARM.Graph @g(%arg0: !spirv.arm.tensor<2x16x25xf16>) -> !spirv.arm.tensor<2x16x1xf16> {
    %0 = spirv.Tosa.ReduceProduct axis = 2, %arg0 : !spirv.arm.tensor<2x16x25xf16> -> !spirv.arm.tensor<2x16x1xf16>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<2x16x1xf16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<2x16x25xf16>) -> !spirv.arm.tensor<2x16x1xf16>, sym_name = "g"}> ({
  ^bb0(%arg0: !spirv.arm.tensor<2x16x25xf16>):
    %0 = "spirv.Tosa.ReduceProduct"(%arg0) <{axis = 2 : i32}> : (!spirv.arm.tensor<2x16x25xf16>) -> !spirv.arm.tensor<2x16x1xf16>
    "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<2x16x1xf16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
