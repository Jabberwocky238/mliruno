#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.ShiftRightArithmetic`: Shift the bits in Base right by the number of bits specified in Shift.     The most-significant bits are filled with the sign bit from Base.
///
/// Result Type must be a scalar or vector of integer type.
///
/// The type of each Base and Shift must be a scalar or vector of integer
/// type. Base and Shift must have the same number of components.  The
/// number of components and bit width of the type of Base must be the same
/// as in Result Type.
///
/// Shift is treated as unsigned. The result is undefined if Shift is
/// greater than or equal to the bit width of the components of Base.
///
/// Results are computed per component.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.ShiftRightArithmetic %0, %1 : i32, i16
/// %5 = spirv.ShiftRightArithmetic %3, %4 : vector<3xi32>, vector<3xi16>
/// ```
#[mlir::op(
    "spirv.ShiftRightArithmetic",
    format = "$operand1 `,` $operand2 attr-dict `:` type($operand1) `,` type($operand2)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameOperandsAndResultShape,
        UsableInSpecConstantOp
    ),
    effects(),
    types(
        "operand1" = Tp::Or(&[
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
            ),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::FixedVector,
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
                ])),
                Tp::Or(&[
                    Tp::NumElements(
                        Cmp::Eq,
                        2
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        3
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        4
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        8
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        16
                    )
                ])
            ])
        ]),
        "operand2" = Tp::Or(&[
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
            ),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::FixedVector,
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
                ])),
                Tp::Or(&[
                    Tp::NumElements(
                        Cmp::Eq,
                        2
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        3
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        4
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        8
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        16
                    )
                ])
            ])
        ]),
        "result" = Tp::Or(&[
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
            ),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::FixedVector,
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
                ])),
                Tp::Or(&[
                    Tp::NumElements(
                        Cmp::Eq,
                        2
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        3
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        4
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        8
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        16
                    )
                ])
            ])
        ])
    ),
    matches("all of {operand1, result} have same type" = Same(
        What::Type,
        &[
            "operand1",
            "result"
        ]
    ))
)]
pub struct ShiftRightArithmeticOp<'a> {
    #[slot(result)]
    pub operand1: ValueId,
    #[slot(operand2_ty)]
    pub operand2: ValueId,
    pub operand2_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept shiftrightarithmetic_accept_0 {
            input: r#"func.func @shift_right_arithmetic(%arg0: vector<4xi32>, %arg1 : vector<4xi8>) -> vector<4xi32> {
  %0 = spirv.ShiftRightArithmetic %arg0, %arg1: vector<4xi32>, vector<4xi8>
  spirv.ReturnValue %0 : vector<4xi32>
}
"#,
            custom: r#"module {
  func.func @shift_right_arithmetic(%arg0: vector<4xi32>, %arg1: vector<4xi8>) -> vector<4xi32> {
    %0 = spirv.ShiftRightArithmetic %arg0, %arg1 : vector<4xi32>, vector<4xi8>
    spirv.ReturnValue %0 : vector<4xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xi32>, vector<4xi8>) -> vector<4xi32>, sym_name = "shift_right_arithmetic"}> ({
  ^bb0(%arg0: vector<4xi32>, %arg1: vector<4xi8>):
    %0 = "spirv.ShiftRightArithmetic"(%arg0, %arg1) : (vector<4xi32>, vector<4xi8>) -> vector<4xi32>
    "spirv.ReturnValue"(%0) : (vector<4xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept shiftrightarithmetic_accept_1 {
            input: r#"func.func @asr_x_0(%arg0 : i32, %arg1: vector<3xi32>) -> (i32, vector<3xi32>) {
  %c0 = spirv.Constant 0 : i32
  %cv0 = spirv.Constant dense<0> : vector<3xi32>

  %0 = spirv.ShiftRightArithmetic %arg0, %c0 : i32, i32
  %1 = spirv.ShiftRightArithmetic %arg1, %cv0 : vector<3xi32>, vector<3xi32>

  return %0, %1 : i32, vector<3xi32>
}

func.func @asr_shift_overflow(%arg0: i32, %arg1: vector<3xi32>) -> (i32, vector<3xi32>) {
  %c32 = spirv.Constant 32 : i32
  %cv = spirv.Constant dense<[6, 18, 128]> : vector<3xi32>

  %0 = spirv.ShiftRightArithmetic %arg0, %c32 : i32, i32
  %1 = spirv.ShiftRightArithmetic %arg1, %cv : vector<3xi32>, vector<3xi32>

  return %0, %1 : i32, vector<3xi32>
}

func.func @const_fold_scalar_asr() -> i32 {
  %c1 = spirv.Constant -131072 : i32  // 0xfffe 0000
  %c2 = spirv.Constant 17 : i32
  %0 = spirv.ShiftRightArithmetic %c1, %c2 : i32, i32

  return %0 : i32
}

func.func @const_fold_vector_asr() -> vector<3xi32> {
  %c1 = spirv.Constant dense<[-2147483648, 239847, 127]> : vector<3xi32>
  %c2 = spirv.Constant dense<[31, 16, 13]> : vector<3xi32>

  %0 = spirv.ShiftRightArithmetic %c1, %c2 : vector<3xi32>, vector<3xi32>

  return %0 : vector<3xi32>
}
"#,
            custom: r#"module {
  func.func @asr_x_0(%arg0: i32, %arg1: vector<3xi32>) -> (i32, vector<3xi32>) {
    %cst0_i32 = spirv.Constant 0 : i32
    %cst_vec_3xi32 = spirv.Constant dense<0> : vector<3xi32>
    %0 = spirv.ShiftRightArithmetic %arg0, %cst0_i32 : i32, i32
    %1 = spirv.ShiftRightArithmetic %arg1, %cst_vec_3xi32 : vector<3xi32>, vector<3xi32>
    return %0, %1 : i32, vector<3xi32>
  }
  func.func @asr_shift_overflow(%arg0: i32, %arg1: vector<3xi32>) -> (i32, vector<3xi32>) {
    %cst32_i32 = spirv.Constant 32 : i32
    %cst_vec_3xi32 = spirv.Constant dense<[6, 18, 128]> : vector<3xi32>
    %0 = spirv.ShiftRightArithmetic %arg0, %cst32_i32 : i32, i32
    %1 = spirv.ShiftRightArithmetic %arg1, %cst_vec_3xi32 : vector<3xi32>, vector<3xi32>
    return %0, %1 : i32, vector<3xi32>
  }
  func.func @const_fold_scalar_asr() -> i32 {
    %cst-131072_i32 = spirv.Constant -131072 : i32
    %cst17_i32 = spirv.Constant 17 : i32
    %0 = spirv.ShiftRightArithmetic %cst-131072_i32, %cst17_i32 : i32, i32
    return %0 : i32
  }
  func.func @const_fold_vector_asr() -> vector<3xi32> {
    %cst_vec_3xi32 = spirv.Constant dense<[-2147483648, 239847, 127]> : vector<3xi32>
    %cst_vec_3xi32_0 = spirv.Constant dense<[31, 16, 13]> : vector<3xi32>
    %0 = spirv.ShiftRightArithmetic %cst_vec_3xi32, %cst_vec_3xi32_0 : vector<3xi32>, vector<3xi32>
    return %0 : vector<3xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, vector<3xi32>) -> (i32, vector<3xi32>), sym_name = "asr_x_0"}> ({
  ^bb0(%arg2: i32, %arg3: vector<3xi32>):
    %10 = "spirv.Constant"() <{value = 0 : i32}> : () -> i32
    %11 = "spirv.Constant"() <{value = dense<0> : vector<3xi32>}> : () -> vector<3xi32>
    %12 = "spirv.ShiftRightArithmetic"(%arg2, %10) : (i32, i32) -> i32
    %13 = "spirv.ShiftRightArithmetic"(%arg3, %11) : (vector<3xi32>, vector<3xi32>) -> vector<3xi32>
    "func.return"(%12, %13) : (i32, vector<3xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, vector<3xi32>) -> (i32, vector<3xi32>), sym_name = "asr_shift_overflow"}> ({
  ^bb0(%arg0: i32, %arg1: vector<3xi32>):
    %6 = "spirv.Constant"() <{value = 32 : i32}> : () -> i32
    %7 = "spirv.Constant"() <{value = dense<[6, 18, 128]> : vector<3xi32>}> : () -> vector<3xi32>
    %8 = "spirv.ShiftRightArithmetic"(%arg0, %6) : (i32, i32) -> i32
    %9 = "spirv.ShiftRightArithmetic"(%arg1, %7) : (vector<3xi32>, vector<3xi32>) -> vector<3xi32>
    "func.return"(%8, %9) : (i32, vector<3xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> i32, sym_name = "const_fold_scalar_asr"}> ({
    %3 = "spirv.Constant"() <{value = -131072 : i32}> : () -> i32
    %4 = "spirv.Constant"() <{value = 17 : i32}> : () -> i32
    %5 = "spirv.ShiftRightArithmetic"(%3, %4) : (i32, i32) -> i32
    "func.return"(%5) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<3xi32>, sym_name = "const_fold_vector_asr"}> ({
    %0 = "spirv.Constant"() <{value = dense<[-2147483648, 239847, 127]> : vector<3xi32>}> : () -> vector<3xi32>
    %1 = "spirv.Constant"() <{value = dense<[31, 16, 13]> : vector<3xi32>}> : () -> vector<3xi32>
    %2 = "spirv.ShiftRightArithmetic"(%0, %1) : (vector<3xi32>, vector<3xi32>) -> vector<3xi32>
    "func.return"(%2) : (vector<3xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
