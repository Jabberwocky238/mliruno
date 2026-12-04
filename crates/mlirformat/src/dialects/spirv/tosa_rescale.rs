#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.Rescale`: Rescale operator.
///
/// Rescale is defined using an integer multiply, add, and shift.
///
/// Rescale supports two precisions of multiplier: 16-bit and 32-bit. The
/// 32-bit multiplier version supports two rounding modes to enable simpler
/// lowering of existing frameworks that use two stage rounding. All arithmetic
/// is designed so that it does not overflow a 64-bit accumulator and that the
/// result fits in 32 bits. In particular, a 48-bit value (represented as a
/// 64-bit value in SPIR-V) cannot be scaled with the 32-bit multiplier because
/// the accumulator would need to have 80 bits.
///
/// The shift and value range are limited to allow a variety of implementations.
/// The limit of 62 on shift allows the shift to be decomposed as two right
/// shifts of 31.
///
/// Unsigned 8- and 16-bit values are only allowed in the Rescale operation,
/// to allow for compatibility with networks which expect unsigned 8-bit or
/// 16-bit tensors for input and output.
///
/// Undefined behaviour may occur if the calculated result underflows or overflows
/// their integer ranges.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_rescale
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_rescale
///
/// #### Example:
/// ```mlir
/// %9 = spirv.Tosa.Rescale scale32 = true, rounding_mode = <DoubleRound>, per_channel = false, input_unsigned = false, output_unsigned = true, %input, %multiplier, %shift, %input_zp, %output_zp : !spirv.arm.tensor<17x29x19xi16>, !spirv.arm.tensor<1xi32>, !spirv.arm.tensor<1xi8>, !spirv.arm.tensor<1xi16>, !spirv.arm.tensor<1xi16> -> !spirv.arm.tensor<17x29x19xi16>
/// ```
///
/// With `per_channel = false`, `%multiplier` and `%shift` are 1D tensors with
/// a single value, so they define one global scale for the whole tensor, while
/// `%input_zp` and `%output_zp` are scalar zero points. For example,
/// `%multiplier = [1073741824]`, `%shift = [30]`, `%input_zp = [0]`, and
/// `%output_zp = [128]` mean "apply one global rescale to every element, then
/// store the result using output zero point 128".
#[mlir::op(
    "spirv.Tosa.Rescale",
    format = "`scale32` `=` $scale32 `,` `rounding_mode` `=` $rounding_mode `,` `per_channel` `=` $per_channel `,` `input_unsigned` `=` $input_unsigned `,` `output_unsigned` `=` $output_unsigned `,` $input `,` $multiplier `,` $shift `,` $input_zp `,` $output_zp attr-dict `:` qualified(type($input)) `,` qualified(type($multiplier)) `,` qualified(type($shift)) `,` qualified(type($input_zp)) `,` qualified(type($output_zp)) `->` qualified(type($output))",
    results(output),
    effects(),
    ods(
        "scale32" = C::Bool,
        "rounding_mode" = C::DialectCases(
            "spirv.tosa_ext_rounding_mode_type",
            Pick::OneOf(&[
                "SingleRound",
                "InexactRound",
                "DoubleRound"
            ])
        ),
        "per_channel" = C::Bool,
        "input_unsigned" = C::Bool,
        "output_unsigned" = C::Bool
    ),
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
                Tp::Int(
                    Some(32),
                    None
                ),
                Tp::Int(
                    Some(64),
                    None
                )
            ]))
        ]),
        "multiplier" = Tp::And(&[
            Tp::Dialect("spirv.arm.tensor"),
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                1
            ),
            Tp::Elem(&Tp::Or(&[
                Tp::Int(
                    Some(16),
                    None
                ),
                Tp::Int(
                    Some(32),
                    None
                )
            ]))
        ]),
        "shift" = Tp::And(&[
            Tp::Dialect("spirv.arm.tensor"),
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                1
            ),
            Tp::Elem(&Tp::Int(
                Some(8),
                Some(Sign::Signless)
            ))
        ]),
        "input_zp" = Tp::And(&[
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                1
            )
        ]),
        "output_zp" = Tp::And(&[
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
                )
            ]))
        ])
    ),
    matches(
        "all of {input, output} have same shape" = Same(
            What::Shape,
            &[
                "input",
                "output"
            ]
        ),
        "all of {input, input_zp} have same element type" = Same(
            What::Elem,
            &[
                "input",
                "input_zp"
            ]
        ),
        "all of {output, output_zp} have same element type" = Same(
            What::Elem,
            &[
                "output",
                "output_zp"
            ]
        )
    )
)]
pub struct TosaRescaleOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[slot(multiplier_ty)]
    pub multiplier: ValueId,
    #[slot(shift_ty)]
    pub shift: ValueId,
    #[slot(input_zp_ty)]
    pub input_zp: ValueId,
    #[slot(output_zp_ty)]
    pub output_zp: ValueId,
    pub scale32: Attribute<'a>,
    #[attr(dialect = "spirv.tosa_ext_rounding_mode_type")]
    pub rounding_mode: Attribute<'a>,
    pub per_channel: Attribute<'a>,
    pub input_unsigned: Attribute<'a>,
    pub output_unsigned: Attribute<'a>,
    pub input_ty: Type<'a>,
    pub multiplier_ty: Type<'a>,
    pub shift_ty: Type<'a>,
    pub input_zp_ty: Type<'a>,
    pub output_zp_ty: Type<'a>,
    pub output: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tosa_rescale_doc {
            input: r#"spirv.ARM.Graph @g(%input: !spirv.arm.tensor<17x29x19xi16>, %multiplier: !spirv.arm.tensor<1xi32>, %shift: !spirv.arm.tensor<1xi8>, %input_zp: !spirv.arm.tensor<1xi16>, %output_zp: !spirv.arm.tensor<1xi16>) -> !spirv.arm.tensor<17x29x19xi16> {
  %9 = spirv.Tosa.Rescale scale32 = true, rounding_mode = <DoubleRound>, per_channel = false, input_unsigned = false, output_unsigned = true, %input, %multiplier, %shift, %input_zp, %output_zp : !spirv.arm.tensor<17x29x19xi16>, !spirv.arm.tensor<1xi32>, !spirv.arm.tensor<1xi8>, !spirv.arm.tensor<1xi16>, !spirv.arm.tensor<1xi16> -> !spirv.arm.tensor<17x29x19xi16>
  spirv.ARM.GraphOutputs %9 : !spirv.arm.tensor<17x29x19xi16>
}
"#,
            custom: r#"module {
  spirv.ARM.Graph @g(%arg0: !spirv.arm.tensor<17x29x19xi16>, %arg1: !spirv.arm.tensor<1xi32>, %arg2: !spirv.arm.tensor<1xi8>, %arg3: !spirv.arm.tensor<1xi16>, %arg4: !spirv.arm.tensor<1xi16>) -> !spirv.arm.tensor<17x29x19xi16> {
    %0 = spirv.Tosa.Rescale scale32 = true, rounding_mode = <DoubleRound>, per_channel = false, input_unsigned = false, output_unsigned = true, %arg0, %arg1, %arg2, %arg3, %arg4 : !spirv.arm.tensor<17x29x19xi16>, !spirv.arm.tensor<1xi32>, !spirv.arm.tensor<1xi8>, !spirv.arm.tensor<1xi16>, !spirv.arm.tensor<1xi16> -> !spirv.arm.tensor<17x29x19xi16>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<17x29x19xi16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<17x29x19xi16>, !spirv.arm.tensor<1xi32>, !spirv.arm.tensor<1xi8>, !spirv.arm.tensor<1xi16>, !spirv.arm.tensor<1xi16>) -> !spirv.arm.tensor<17x29x19xi16>, sym_name = "g"}> ({
  ^bb0(%arg0: !spirv.arm.tensor<17x29x19xi16>, %arg1: !spirv.arm.tensor<1xi32>, %arg2: !spirv.arm.tensor<1xi8>, %arg3: !spirv.arm.tensor<1xi16>, %arg4: !spirv.arm.tensor<1xi16>):
    %0 = "spirv.Tosa.Rescale"(%arg0, %arg1, %arg2, %arg3, %arg4) <{input_unsigned = false, output_unsigned = true, per_channel = false, rounding_mode = #spirv.tosa_ext_rounding_mode_type<DoubleRound>, scale32 = true}> : (!spirv.arm.tensor<17x29x19xi16>, !spirv.arm.tensor<1xi32>, !spirv.arm.tensor<1xi8>, !spirv.arm.tensor<1xi16>, !spirv.arm.tensor<1xi16>) -> !spirv.arm.tensor<17x29x19xi16>
    "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<17x29x19xi16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
