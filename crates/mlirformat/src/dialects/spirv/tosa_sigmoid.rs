#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.Sigmoid`: Sigmoid operator.
///
/// Applies the sigmoid logistic function to each element of the input tensor:
/// $ sigmoid(x) = \frac{1}{1 + e^{-x}} $.
///
/// For quantized integer data types, the `spirv.Tosa.Table` operator should be used instead.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_sigmoid
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_sigmoid
///
/// #### Example:
/// ```mlir
/// %0 = spirv.Tosa.Sigmoid %input : !spirv.arm.tensor<28x43x45xf32> -> !spirv.arm.tensor<28x43x45xf32>
/// ```
#[mlir::op(
    "spirv.Tosa.Sigmoid",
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
    matches("all of {input, output} have same type" = Same(
        What::Type,
        &[
            "input",
            "output"
        ]
    ))
)]
pub struct TosaSigmoidOp<'a> {
    #[slot(output)]
    pub input: ValueId,
    pub output: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tosa_sigmoid_doc {
            input: r#"spirv.ARM.Graph @g(%input: !spirv.arm.tensor<28x43x45xf32>) -> !spirv.arm.tensor<28x43x45xf32> {
  %0 = spirv.Tosa.Sigmoid %input : !spirv.arm.tensor<28x43x45xf32> -> !spirv.arm.tensor<28x43x45xf32>
  spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<28x43x45xf32>
}
"#,
            custom: r#"module {
  spirv.ARM.Graph @g(%arg0: !spirv.arm.tensor<28x43x45xf32>) -> !spirv.arm.tensor<28x43x45xf32> {
    %0 = spirv.Tosa.Sigmoid %arg0 : !spirv.arm.tensor<28x43x45xf32> -> !spirv.arm.tensor<28x43x45xf32>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<28x43x45xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<28x43x45xf32>) -> !spirv.arm.tensor<28x43x45xf32>, sym_name = "g"}> ({
  ^bb0(%arg0: !spirv.arm.tensor<28x43x45xf32>):
    %0 = "spirv.Tosa.Sigmoid"(%arg0) : (!spirv.arm.tensor<28x43x45xf32>) -> !spirv.arm.tensor<28x43x45xf32>
    "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<28x43x45xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
