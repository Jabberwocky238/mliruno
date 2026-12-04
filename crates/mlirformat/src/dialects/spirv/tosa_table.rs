#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.Table`: Table lookup operator.
///
/// Table lookup operation. For int8_t, perform a 256 entry table lookup
/// returning an int8_t value. For int16_t tables, the int16_t input is treated
/// as a fixed-point 9.7 value. The most significant 9 bits are used to index
/// into the table. The fractional 7 bits are used to interpolate based on
/// table[index] and table[index+1]. The behavior is undefined if during the
/// interpolation step, the integer subtraction table[index+1] - table[index]
/// overflows or underflows the signed int16 range.
///
/// For int16_t inputs, this operator returns a 16.7 interpolated value in an
/// int32_t. This value can then be input to the `spirv.Tosa.Rescale` operator
/// to scale to the required output data type. Note that int16_t table has 513
/// values to handle table[index+1] when index=511.
///
/// An int16_t to int16_t table lookup can be constructed as follows:
/// * Use the table operator to produce a fixed point 16.7 interpolated result
/// * Use `spirv.Tosa.Rescale` (in_t=int32_t, out_t=int16_t, scale=1<<14, shift=21)
///   to scale the output to int16_t range (or alternate scale as required)
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_table
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_table
///
/// #### Example:
/// ```mlir
/// %1 = spirv.Tosa.Table %input, %table : !spirv.arm.tensor<3x2x15x7xi8>, !spirv.arm.tensor<256xi8> -> !spirv.arm.tensor<3x2x15x7xi8>
/// ```
///
/// In the example, `%table` is the 256-entry lookup table, such as a
/// precomputed quantized activation curve.
#[mlir::op(
    "spirv.Tosa.Table",
    format = "$input1 `,` $table attr-dict `:` qualified(type($input1)) `,` qualified(type($table)) `->` qualified(type($output))",
    results(output),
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
                    Some(8),
                    None
                ),
                Tp::Int(
                    Some(16),
                    None
                )
            ]))
        ]),
        "table" = Tp::And(&[
            Tp::Dialect("spirv.arm.tensor"),
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                1
            ),
            Tp::Elem(&Tp::Or(&[
                Tp::Int(
                    Some(8),
                    None
                ),
                Tp::Int(
                    Some(16),
                    None
                )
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
                    Some(Sign::Signless)
                ),
                Tp::Int(
                    Some(32),
                    Some(Sign::Signless)
                )
            ]))
        ])
    ),
    matches(
        "all of {input1, table} have same element type" = Same(
            What::Elem,
            &[
                "input1",
                "table"
            ]
        ),
        "all of {input1, output} have same shape" = Same(
            What::Shape,
            &[
                "input1",
                "output"
            ]
        )
    )
)]
pub struct TosaTableOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(table_ty)]
    pub table: ValueId,
    pub input1_ty: Type<'a>,
    pub table_ty: Type<'a>,
    pub output: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tosa_table_doc {
            input: r#"spirv.ARM.Graph @g(%input: !spirv.arm.tensor<3x2x15x7xi8>, %table: !spirv.arm.tensor<256xi8>) -> !spirv.arm.tensor<3x2x15x7xi8> {
  %1 = spirv.Tosa.Table %input, %table : !spirv.arm.tensor<3x2x15x7xi8>, !spirv.arm.tensor<256xi8> -> !spirv.arm.tensor<3x2x15x7xi8>
  spirv.ARM.GraphOutputs %1 : !spirv.arm.tensor<3x2x15x7xi8>
}
"#,
            custom: r#"module {
  spirv.ARM.Graph @g(%arg0: !spirv.arm.tensor<3x2x15x7xi8>, %arg1: !spirv.arm.tensor<256xi8>) -> !spirv.arm.tensor<3x2x15x7xi8> {
    %0 = spirv.Tosa.Table %arg0, %arg1 : !spirv.arm.tensor<3x2x15x7xi8>, !spirv.arm.tensor<256xi8> -> !spirv.arm.tensor<3x2x15x7xi8>
    spirv.ARM.GraphOutputs %0 : !spirv.arm.tensor<3x2x15x7xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<3x2x15x7xi8>, !spirv.arm.tensor<256xi8>) -> !spirv.arm.tensor<3x2x15x7xi8>, sym_name = "g"}> ({
  ^bb0(%arg0: !spirv.arm.tensor<3x2x15x7xi8>, %arg1: !spirv.arm.tensor<256xi8>):
    %0 = "spirv.Tosa.Table"(%arg0, %arg1) : (!spirv.arm.tensor<3x2x15x7xi8>, !spirv.arm.tensor<256xi8>) -> !spirv.arm.tensor<3x2x15x7xi8>
    "spirv.ARM.GraphOutputs"(%0) : (!spirv.arm.tensor<3x2x15x7xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
