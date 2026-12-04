#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.BitwiseOr`: Result is 1 if either Operand 1 or Operand 2 is 1. Result is 0 if both     Operand 1 and Operand 2 are 0.
///
/// Results are computed per component, and within each component, per bit.
///
/// Result Type must be a scalar or vector of integer type.  The type of
/// Operand 1 and Operand 2  must be a scalar or vector of integer type.
/// They must have the same number of components as Result Type. They must
/// have the same component width as Result Type.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.BitwiseOr %0, %1 : i32
/// %2 = spirv.BitwiseOr %0, %1 : vector<4xi32>
/// ```
#[mlir::op(
    "spirv.BitwiseOr",
    format = "$operand1 `,` $operand2 attr-dict `:` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        IsCommutative,
        SameOperandsAndResultType,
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
    )
)]
pub struct BitwiseOrOp<'a> {
    #[slot(result)]
    pub operand1: ValueId,
    #[slot(result)]
    pub operand2: ValueId,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept bitwiseor_accept_0 {
            input: r#"func.func @bitwise_or_scalar(%arg: i32) -> i32 {
  %0 = spirv.BitwiseOr %arg, %arg : i32
  return %0 : i32
}

func.func @bitwise_or_vector(%arg: vector<4xi32>) -> vector<4xi32> {
  %0 = spirv.BitwiseOr %arg, %arg : vector<4xi32>
  return %0 : vector<4xi32>
}

func.func @bitwise_or_zero(%arg: i32) -> i32 {
  %zero = spirv.Constant 0 : i32
  %0 = spirv.BitwiseOr %arg, %zero : i32
  return %0 : i32
}

func.func @bitwise_or_zero_vector(%arg: vector<4xi32>) -> vector<4xi32> {
  %zero = spirv.Constant dense<0> : vector<4xi32>
  %0 = spirv.BitwiseOr %arg, %zero : vector<4xi32>
  return %0 : vector<4xi32>
}

func.func @bitwise_or_all_ones(%arg: i8) -> i8 {
  %ones = spirv.Constant 255 : i8
  %0 = spirv.BitwiseOr %arg, %ones : i8
  return %0 : i8
}

func.func @bitwise_or_all_ones_vector(%arg: vector<3xi8>) -> vector<3xi8> {
  %ones = spirv.Constant dense<255> : vector<3xi8>
  %0 = spirv.BitwiseOr %arg, %ones : vector<3xi8>
  return %0 : vector<3xi8>
}
"#,
            custom: r#"module {
  func.func @bitwise_or_scalar(%arg0: i32) -> i32 {
    %0 = spirv.BitwiseOr %arg0, %arg0 : i32
    return %0 : i32
  }
  func.func @bitwise_or_vector(%arg0: vector<4xi32>) -> vector<4xi32> {
    %0 = spirv.BitwiseOr %arg0, %arg0 : vector<4xi32>
    return %0 : vector<4xi32>
  }
  func.func @bitwise_or_zero(%arg0: i32) -> i32 {
    %cst0_i32 = spirv.Constant 0 : i32
    %0 = spirv.BitwiseOr %arg0, %cst0_i32 : i32
    return %0 : i32
  }
  func.func @bitwise_or_zero_vector(%arg0: vector<4xi32>) -> vector<4xi32> {
    %cst_vec_4xi32 = spirv.Constant dense<0> : vector<4xi32>
    %0 = spirv.BitwiseOr %arg0, %cst_vec_4xi32 : vector<4xi32>
    return %0 : vector<4xi32>
  }
  func.func @bitwise_or_all_ones(%arg0: i8) -> i8 {
    %cst-1_i8 = spirv.Constant -1 : i8
    %0 = spirv.BitwiseOr %arg0, %cst-1_i8 : i8
    return %0 : i8
  }
  func.func @bitwise_or_all_ones_vector(%arg0: vector<3xi8>) -> vector<3xi8> {
    %cst_vec_3xi8 = spirv.Constant dense<-1> : vector<3xi8>
    %0 = spirv.BitwiseOr %arg0, %cst_vec_3xi8 : vector<3xi8>
    return %0 : vector<3xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> i32, sym_name = "bitwise_or_scalar"}> ({
  ^bb0(%arg5: i32):
    %9 = "spirv.BitwiseOr"(%arg5, %arg5) : (i32, i32) -> i32
    "func.return"(%9) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xi32>) -> vector<4xi32>, sym_name = "bitwise_or_vector"}> ({
  ^bb0(%arg4: vector<4xi32>):
    %8 = "spirv.BitwiseOr"(%arg4, %arg4) : (vector<4xi32>, vector<4xi32>) -> vector<4xi32>
    "func.return"(%8) : (vector<4xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> i32, sym_name = "bitwise_or_zero"}> ({
  ^bb0(%arg3: i32):
    %6 = "spirv.Constant"() <{value = 0 : i32}> : () -> i32
    %7 = "spirv.BitwiseOr"(%arg3, %6) : (i32, i32) -> i32
    "func.return"(%7) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xi32>) -> vector<4xi32>, sym_name = "bitwise_or_zero_vector"}> ({
  ^bb0(%arg2: vector<4xi32>):
    %4 = "spirv.Constant"() <{value = dense<0> : vector<4xi32>}> : () -> vector<4xi32>
    %5 = "spirv.BitwiseOr"(%arg2, %4) : (vector<4xi32>, vector<4xi32>) -> vector<4xi32>
    "func.return"(%5) : (vector<4xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i8) -> i8, sym_name = "bitwise_or_all_ones"}> ({
  ^bb0(%arg1: i8):
    %2 = "spirv.Constant"() <{value = -1 : i8}> : () -> i8
    %3 = "spirv.BitwiseOr"(%arg1, %2) : (i8, i8) -> i8
    "func.return"(%3) : (i8) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xi8>) -> vector<3xi8>, sym_name = "bitwise_or_all_ones_vector"}> ({
  ^bb0(%arg0: vector<3xi8>):
    %0 = "spirv.Constant"() <{value = dense<-1> : vector<3xi8>}> : () -> vector<3xi8>
    %1 = "spirv.BitwiseOr"(%arg0, %0) : (vector<3xi8>, vector<3xi8>) -> vector<3xi8>
    "func.return"(%1) : (vector<3xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept bitwiseor_accept_1 {
            input: r#"func.func @bitwise_or_x_x(%arg0: i32, %arg1: vector<3xi32>) -> (i32, vector<3xi32>) {
  %0 = spirv.BitwiseOr %arg0, %arg0 : i32
  %1 = spirv.BitwiseOr %arg1, %arg1 : vector<3xi32>

  return %0, %1 : i32, vector<3xi32>
}

func.func @bitwise_or_x_0(%arg0: i32, %arg1: vector<3xi32>) -> (i32, vector<3xi32>) {
  %c1 = spirv.Constant 0 : i32
  %cv1 = spirv.Constant dense<0> : vector<3xi32>
  %0 = spirv.BitwiseOr %arg0, %c1 : i32
  %1 = spirv.BitwiseOr %arg1, %cv1 : vector<3xi32>

  return %0, %1 : i32, vector<3xi32>
}

func.func @bitwise_or_x_n1(%arg0 : i32, %arg1 : vector<3xi32>) -> (i32, vector<3xi32>) {
  %cn1 = spirv.Constant -1 : i32
  %cvn1 = spirv.Constant dense<-1> : vector<3xi32>
  %0 = spirv.BitwiseOr %arg0, %cn1 : i32
  %1 = spirv.BitwiseOr %arg1, %cvn1 : vector<3xi32>

  return %0, %1 : i32, vector<3xi32>
}

func.func @const_fold_scalar_bor() -> i32 {
  %c1 = spirv.Constant -268464129 : i32   // 0xefff 8fff
  %c2 = spirv.Constant 268464128: i32     // 0x1000 7000

  %0 = spirv.BitwiseOr %c1, %c2 : i32

  return %0 : i32
}

func.func @const_fold_vector_bor() -> vector<3xi32> {
  %c1 = spirv.Constant dense<[42, -55, 127]> : vector<3xi32>
  %c2 = spirv.Constant dense<[-3, -15, 28]> : vector<3xi32>

  %0 = spirv.BitwiseOr %c1, %c2 : vector<3xi32>

  return %0 : vector<3xi32>
}
"#,
            custom: r#"module {
  func.func @bitwise_or_x_x(%arg0: i32, %arg1: vector<3xi32>) -> (i32, vector<3xi32>) {
    %0 = spirv.BitwiseOr %arg0, %arg0 : i32
    %1 = spirv.BitwiseOr %arg1, %arg1 : vector<3xi32>
    return %0, %1 : i32, vector<3xi32>
  }
  func.func @bitwise_or_x_0(%arg0: i32, %arg1: vector<3xi32>) -> (i32, vector<3xi32>) {
    %cst0_i32 = spirv.Constant 0 : i32
    %cst_vec_3xi32 = spirv.Constant dense<0> : vector<3xi32>
    %0 = spirv.BitwiseOr %arg0, %cst0_i32 : i32
    %1 = spirv.BitwiseOr %arg1, %cst_vec_3xi32 : vector<3xi32>
    return %0, %1 : i32, vector<3xi32>
  }
  func.func @bitwise_or_x_n1(%arg0: i32, %arg1: vector<3xi32>) -> (i32, vector<3xi32>) {
    %cst-1_i32 = spirv.Constant -1 : i32
    %cst_vec_3xi32 = spirv.Constant dense<-1> : vector<3xi32>
    %0 = spirv.BitwiseOr %arg0, %cst-1_i32 : i32
    %1 = spirv.BitwiseOr %arg1, %cst_vec_3xi32 : vector<3xi32>
    return %0, %1 : i32, vector<3xi32>
  }
  func.func @const_fold_scalar_bor() -> i32 {
    %cst-268464129_i32 = spirv.Constant -268464129 : i32
    %cst268464128_i32 = spirv.Constant 268464128 : i32
    %0 = spirv.BitwiseOr %cst-268464129_i32, %cst268464128_i32 : i32
    return %0 : i32
  }
  func.func @const_fold_vector_bor() -> vector<3xi32> {
    %cst_vec_3xi32 = spirv.Constant dense<[42, -55, 127]> : vector<3xi32>
    %cst_vec_3xi32_0 = spirv.Constant dense<[-3, -15, 28]> : vector<3xi32>
    %0 = spirv.BitwiseOr %cst_vec_3xi32, %cst_vec_3xi32_0 : vector<3xi32>
    return %0 : vector<3xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, vector<3xi32>) -> (i32, vector<3xi32>), sym_name = "bitwise_or_x_x"}> ({
  ^bb0(%arg4: i32, %arg5: vector<3xi32>):
    %14 = "spirv.BitwiseOr"(%arg4, %arg4) : (i32, i32) -> i32
    %15 = "spirv.BitwiseOr"(%arg5, %arg5) : (vector<3xi32>, vector<3xi32>) -> vector<3xi32>
    "func.return"(%14, %15) : (i32, vector<3xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, vector<3xi32>) -> (i32, vector<3xi32>), sym_name = "bitwise_or_x_0"}> ({
  ^bb0(%arg2: i32, %arg3: vector<3xi32>):
    %10 = "spirv.Constant"() <{value = 0 : i32}> : () -> i32
    %11 = "spirv.Constant"() <{value = dense<0> : vector<3xi32>}> : () -> vector<3xi32>
    %12 = "spirv.BitwiseOr"(%arg2, %10) : (i32, i32) -> i32
    %13 = "spirv.BitwiseOr"(%arg3, %11) : (vector<3xi32>, vector<3xi32>) -> vector<3xi32>
    "func.return"(%12, %13) : (i32, vector<3xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, vector<3xi32>) -> (i32, vector<3xi32>), sym_name = "bitwise_or_x_n1"}> ({
  ^bb0(%arg0: i32, %arg1: vector<3xi32>):
    %6 = "spirv.Constant"() <{value = -1 : i32}> : () -> i32
    %7 = "spirv.Constant"() <{value = dense<-1> : vector<3xi32>}> : () -> vector<3xi32>
    %8 = "spirv.BitwiseOr"(%arg0, %6) : (i32, i32) -> i32
    %9 = "spirv.BitwiseOr"(%arg1, %7) : (vector<3xi32>, vector<3xi32>) -> vector<3xi32>
    "func.return"(%8, %9) : (i32, vector<3xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> i32, sym_name = "const_fold_scalar_bor"}> ({
    %3 = "spirv.Constant"() <{value = -268464129 : i32}> : () -> i32
    %4 = "spirv.Constant"() <{value = 268464128 : i32}> : () -> i32
    %5 = "spirv.BitwiseOr"(%3, %4) : (i32, i32) -> i32
    "func.return"(%5) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<3xi32>, sym_name = "const_fold_vector_bor"}> ({
    %0 = "spirv.Constant"() <{value = dense<[42, -55, 127]> : vector<3xi32>}> : () -> vector<3xi32>
    %1 = "spirv.Constant"() <{value = dense<[-3, -15, 28]> : vector<3xi32>}> : () -> vector<3xi32>
    %2 = "spirv.BitwiseOr"(%0, %1) : (vector<3xi32>, vector<3xi32>) -> vector<3xi32>
    "func.return"(%2) : (vector<3xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify bitwiseor_reject_verify_2 {
            input: r#"func.func @bitwise_or_float(%arg0: f16, %arg1: f16) -> f16 {
  %0 = spirv.BitwiseOr %arg0, %arg1 : f16
  return %0 : f16
}
"#,
            error: r#"'spirv.BitwiseOr' op operand #0 must be 8/16/32/64-bit integer or fixed-length vector of 8/16/32/64-bit integer values of length 2/3/4/8/16 of ranks 1, but got 'f16'"#,
        }
    }
}
