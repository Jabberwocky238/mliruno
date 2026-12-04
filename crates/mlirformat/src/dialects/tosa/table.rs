#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.table`: Table lookup operator.
///
/// Table lookup operation. For int8_t TABLE operation, perform a 256 entry
/// table lookup returning an int8_t value. For int16_t tables, the int16_t
/// input is treated as a fixed-point 9.7 value. The most significant 9 bits
/// are used to index into the table. The fractional 7 bits are used to
/// interpolate based on table[index] and table[index+1]. For int16_t inputs,
/// the TABLE operator returns a 16.7 interpolated value in an int32_t. This
/// value can then be input to the RESCALE operator to scale to the required
/// output data type. Note that int16_t table has 513 values to handle
/// table[index+1] when index=511.
///
/// An int16_t to int16_t table lookup can be constructed in TOSA as follows:
/// * Use the TABLE operator to produce a fixed point 16.7 interpolated result
/// * Use RESCALE (in_t=int32_t, out_t=int16_t, scale=1<<14, shift=21) to
///   scale the output to int16_t range (or alternate scale as required)
///
/// This operation is not pure. Undefined behaviour may occur if the calculated
/// slope is out of range.
#[mlir::op(
    "tosa.table",
    format = "$input1 `,` $table attr-dict `:` functional-type($input1 $table, $output)",
    results(output),
    traits(
        TosaOp,
        TosaResolvableShapeOperands
    ),
    effects(),
    kinds(
        operands = [
            K::Tensor,
            K::Tensor
        ],
        results = [K::Tensor]
    ),
    types(
        "input1" = Tp::And(&[
            Tp::Tensor,
            Tp::Or(&[
                Tp::And(&[
                    Tp::RankedTensor,
                    Tp::DimsNonZero
                ]),
                Tp::UnrankedTensor
            ])
        ]),
        "table" = Tp::Or(&[
            Tp::UnrankedTensor,
            Tp::And(&[
                Tp::RankedTensor,
                Tp::DimsNonZero,
                Tp::HasRank,
                Tp::Rank(
                    Cmp::Eq,
                    1
                )
            ])
        ]),
        "output" = Tp::And(&[
            Tp::Tensor,
            Tp::Or(&[
                Tp::And(&[
                    Tp::RankedTensor,
                    Tp::DimsNonZero
                ]),
                Tp::UnrankedTensor
            ])
        ])
    )
)]
pub struct TableOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(table_ty)]
    pub table: ValueId,
    pub input1_ty: Type<'a>,
    pub table_ty: Type<'a>,
    pub output: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept table_accept_0 {
            input: r#"func.func @test_table_non_const(%arg0 : tensor<4x5xi8>, %arg1 : tensor<256xi8>) -> () {
  %0 = tosa.table %arg0, %arg1 : (tensor<4x5xi8>, tensor<256xi8>) -> tensor<4x5xi8>
  return
}
"#,
            custom: r#"module {
  func.func @test_table_non_const(%arg0: tensor<4x5xi8>, %arg1: tensor<256xi8>) {
    %0 = tosa.table %arg0, %arg1 : (tensor<4x5xi8>, tensor<256xi8>) -> tensor<4x5xi8>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<4x5xi8>, tensor<256xi8>) -> (), sym_name = "test_table_non_const"}> ({
  ^bb0(%arg0: tensor<4x5xi8>, %arg1: tensor<256xi8>):
    %0 = "tosa.table"(%arg0, %arg1) : (tensor<4x5xi8>, tensor<256xi8>) -> tensor<4x5xi8>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept table_accept_1 {
            input: r#"func.func @table_int(%arg0: tensor<3x2xi8>, %arg1: tensor<256xi8>) -> tensor<3x2xi8> {
  %res = tosa.table %arg0, %arg1 : (tensor<3x2xi8>, tensor<256xi8>) -> tensor<3x2xi8>
  return %res : tensor<3x2xi8>
}
"#,
            custom: r#"module {
  func.func @table_int(%arg0: tensor<3x2xi8>, %arg1: tensor<256xi8>) -> tensor<3x2xi8> {
    %0 = tosa.table %arg0, %arg1 : (tensor<3x2xi8>, tensor<256xi8>) -> tensor<3x2xi8>
    return %0 : tensor<3x2xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<3x2xi8>, tensor<256xi8>) -> tensor<3x2xi8>, sym_name = "table_int"}> ({
  ^bb0(%arg0: tensor<3x2xi8>, %arg1: tensor<256xi8>):
    %0 = "tosa.table"(%arg0, %arg1) : (tensor<3x2xi8>, tensor<256xi8>) -> tensor<3x2xi8>
    "func.return"(%0) : (tensor<3x2xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept table_accept_2 {
            input: r#"func.func @main(%arg0: tensor<64xi32>, %arg1: tensor<513x!quant.uniform<i16:f32, 1.0:0>>) -> tensor<64x!quant.uniform<i16:f32, 1.0:0>> {
    %0 = tosa.table %arg0, %arg1 : (tensor<64xi32>, tensor<513x!quant.uniform<i16:f32, 1.000000e+00>>) -> tensor<64x!quant.uniform<i16:f32, 1.000000e+00>>
    return %0 : tensor<64x!quant.uniform<i16:f32, 1.0:0>>
}
"#,
            custom: r#"module {
  func.func @main(%arg0: tensor<64xi32>, %arg1: tensor<513x!quant.uniform<i16:f32, 1.000000e+00>>) -> tensor<64x!quant.uniform<i16:f32, 1.000000e+00>> {
    %0 = tosa.table %arg0, %arg1 : (tensor<64xi32>, tensor<513x!quant.uniform<i16:f32, 1.000000e+00>>) -> tensor<64x!quant.uniform<i16:f32, 1.000000e+00>>
    return %0 : tensor<64x!quant.uniform<i16:f32, 1.000000e+00>>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<64xi32>, tensor<513x!quant.uniform<i16:f32, 1.000000e+00>>) -> tensor<64x!quant.uniform<i16:f32, 1.000000e+00>>, sym_name = "main"}> ({
  ^bb0(%arg0: tensor<64xi32>, %arg1: tensor<513x!quant.uniform<i16:f32, 1.000000e+00>>):
    %0 = "tosa.table"(%arg0, %arg1) : (tensor<64xi32>, tensor<513x!quant.uniform<i16:f32, 1.000000e+00>>) -> tensor<64x!quant.uniform<i16:f32, 1.000000e+00>>
    "func.return"(%0) : (tensor<64x!quant.uniform<i16:f32, 1.000000e+00>>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
