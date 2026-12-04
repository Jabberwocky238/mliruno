#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.Clamp`: Computes Clamp(min, max).
///
/// Clamp to an arbitrary minimum and maximum value. Maximum and minimum values
/// are specified as values in the range of the input type. Integer element
/// types are always interpreted as signed.
/// No zero point subtraction is done to the values, thus to clamp to the zero
/// point value, the zero point itself should be supplied as the minimum value.
/// NaN Propagation Mode is ignored for inputs using integer element types.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_clamp
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_clamp
///
/// #### Example:
/// ```mlir
/// %3 = spirv.Tosa.Clamp min_val = -102 : i8, max_val = -100 : i8, nan_mode = <Propagate>, %input : !spirv.arm.tensor<27x44x55xi8> -> !spirv.arm.tensor<27x44x55xi8>
/// %3 = spirv.Tosa.Clamp min_val = -1.19339396E+38 : f32, max_val = 2.38255944E+38 : f32, nan_mode = <Ignore>, %input : !spirv.arm.tensor<18x5x17x6xf32> -> !spirv.arm.tensor<18x5x17x6xf32>
/// ```
#[mlir::op(
    "spirv.Tosa.Clamp",
    format = "`min_val` `=` $min_val `,` `max_val` `=` $max_val `,` `nan_mode` `=` $nan_mode `,` $input attr-dict `:` qualified(type($input)) `->` qualified(type($output))",
    results(output),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("nan_mode" = C::DialectCases(
        "spirv.tosa_ext_nan_propagation_mode_type",
        Pick::OneOf(&[
            "Propagate",
            "Ignore"
        ])
    )),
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
                    Some(8),
                    None
                ),
                Tp::Int(
                    Some(16),
                    None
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
                    Some(8),
                    None
                ),
                Tp::Int(
                    Some(16),
                    None
                ),
                Tp::Float(FloatKind::F16),
                Tp::Float(FloatKind::F32),
                Tp::Float(FloatKind::BF16)
            ]))
        ])
    ),
    matches(
        "all of {input, output} have same type" = Same(
            What::Type,
            &[
                "input",
                "output"
            ]
        ),
        "all of {input, output, min_val, max_val} have same element type" = Same(
            What::Elem,
            &[
                "input",
                "output",
                "min_val",
                "max_val"
            ]
        )
    )
)]
pub struct TosaClampOp<'a> {
    #[slot(output)]
    pub input: ValueId,
    pub min_val: Attribute<'a>,
    pub max_val: Attribute<'a>,
    #[attr(dialect = "spirv.tosa_ext_nan_propagation_mode_type")]
    pub nan_mode: Attribute<'a>,
    pub output: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tosa_clamp_doc {
            input: r#"spirv.ARM.Graph @g(%input: !spirv.arm.tensor<27x44x55xi8>) -> !spirv.arm.tensor<27x44x55xi8> {
  %3 = spirv.Tosa.Clamp min_val = -102 : i8, max_val = -100 : i8, nan_mode = <Propagate>, %input : !spirv.arm.tensor<27x44x55xi8> -> !spirv.arm.tensor<27x44x55xi8>
  spirv.ARM.GraphOutputs %3 : !spirv.arm.tensor<27x44x55xi8>
}
"#,
            custom: r#"module {
  spirv.ARM.Graph @g(%arg0: !spirv.arm.tensor<27x44x55xi8>) -> !spirv.arm.tensor<27x44x55xi8> {
    %0 = spirv.Tosa.Clamp min_val = -102 : i8, max_val = -100 : i8, nan_mode = <Propagate>, %arg0 : !spirv.arm.tensor<27x44x55xi8> -> !spirv.arm.tensor<27x44x55xi8>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<27x44x55xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<27x44x55xi8>) -> !spirv.arm.tensor<27x44x55xi8>, sym_name = "g"}> ({
  ^bb0(%arg0: !spirv.arm.tensor<27x44x55xi8>):
    %0 = "spirv.Tosa.Clamp"(%arg0) <{max_val = -100 : i8, min_val = -102 : i8, nan_mode = #spirv.tosa_ext_nan_propagation_mode_type<Propagate>}> : (!spirv.arm.tensor<27x44x55xi8>) -> !spirv.arm.tensor<27x44x55xi8>
    "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<27x44x55xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
