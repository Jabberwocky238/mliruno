#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.BitwiseXor`: Result is 1 if exactly one of Operand 1 or Operand 2 is 1. Result is 0     if Operand 1 and Operand 2 have the same value.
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
/// %2 = spirv.BitwiseXor %0, %1 : i32
/// %2 = spirv.BitwiseXor %0, %1 : vector<4xi32>
/// ```
#[mlir::op(
    "spirv.BitwiseXor",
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
pub struct BitwiseXorOp<'a> {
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
        accept bitwisexor_accept_0 {
            input: r#"func.func @bitwise_xor_scalar(%arg: i32) -> i32 {
  %c1 = spirv.Constant 1 : i32 // using constant to avoid folding
  %0 = spirv.BitwiseXor %c1, %arg : i32
  return %0 : i32
}

func.func @bitwise_xor_vector(%arg: vector<4xi32>) -> vector<4xi32> {
  %c1 = spirv.Constant dense<1> : vector<4xi32> // using constant to avoid folding
  %0 = spirv.BitwiseXor %c1, %arg : vector<4xi32>
  return %0 : vector<4xi32>
}
"#,
            custom: r#"module {
  func.func @bitwise_xor_scalar(%arg0: i32) -> i32 {
    %cst1_i32 = spirv.Constant 1 : i32
    %0 = spirv.BitwiseXor %cst1_i32, %arg0 : i32
    return %0 : i32
  }
  func.func @bitwise_xor_vector(%arg0: vector<4xi32>) -> vector<4xi32> {
    %cst_vec_4xi32 = spirv.Constant dense<1> : vector<4xi32>
    %0 = spirv.BitwiseXor %cst_vec_4xi32, %arg0 : vector<4xi32>
    return %0 : vector<4xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> i32, sym_name = "bitwise_xor_scalar"}> ({
  ^bb0(%arg1: i32):
    %2 = "spirv.Constant"() <{value = 1 : i32}> : () -> i32
    %3 = "spirv.BitwiseXor"(%2, %arg1) : (i32, i32) -> i32
    "func.return"(%3) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xi32>) -> vector<4xi32>, sym_name = "bitwise_xor_vector"}> ({
  ^bb0(%arg0: vector<4xi32>):
    %0 = "spirv.Constant"() <{value = dense<1> : vector<4xi32>}> : () -> vector<4xi32>
    %1 = "spirv.BitwiseXor"(%0, %arg0) : (vector<4xi32>, vector<4xi32>) -> vector<4xi32>
    "func.return"(%1) : (vector<4xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept bitwisexor_accept_1 {
            input: r#"func.func @bitwise_xor_x_0(%arg0: i32, %arg1: vector<3xi32>) -> (i32, vector<3xi32>) {
  %c0 = spirv.Constant 0 : i32
  %cv0 = spirv.Constant dense<0> : vector<3xi32>

  %0 = spirv.BitwiseXor %arg0, %c0 : i32
  %1 = spirv.BitwiseXor %arg1, %cv0 : vector<3xi32>

  return %0, %1 : i32, vector<3xi32>
}

func.func @bitwise_xor_x_x(%arg0 : i32, %arg1 : vector<3xi32>) -> (i32, vector<3xi32>) {
  %0 = spirv.BitwiseXor %arg0, %arg0 : i32
  %1 = spirv.BitwiseXor %arg1, %arg1 : vector<3xi32>

  return %0, %1 : i32, vector<3xi32>
}

func.func @const_fold_scalar_bxor() -> i32 {
  %c1 = spirv.Constant 4294967295 : i32  // 2^32 - 1: 0xffff ffff
  %c2 = spirv.Constant -2147483648 : i32 // -2^31   : 0x8000 0000

  %0 = spirv.BitwiseXor %c1, %c2 : i32

  return %0 : i32
}

func.func @const_fold_vector_bxor() -> vector<3xi32> {
  %c1 = spirv.Constant dense<[42, -55, 127]> : vector<3xi32>
  %c2 = spirv.Constant dense<[-3, -15, 28]> : vector<3xi32>

  %0 = spirv.BitwiseXor %c1, %c2 : vector<3xi32>

  return %0 : vector<3xi32>
}
"#,
            custom: r#"module {
  func.func @bitwise_xor_x_0(%arg0: i32, %arg1: vector<3xi32>) -> (i32, vector<3xi32>) {
    %cst0_i32 = spirv.Constant 0 : i32
    %cst_vec_3xi32 = spirv.Constant dense<0> : vector<3xi32>
    %0 = spirv.BitwiseXor %arg0, %cst0_i32 : i32
    %1 = spirv.BitwiseXor %arg1, %cst_vec_3xi32 : vector<3xi32>
    return %0, %1 : i32, vector<3xi32>
  }
  func.func @bitwise_xor_x_x(%arg0: i32, %arg1: vector<3xi32>) -> (i32, vector<3xi32>) {
    %0 = spirv.BitwiseXor %arg0, %arg0 : i32
    %1 = spirv.BitwiseXor %arg1, %arg1 : vector<3xi32>
    return %0, %1 : i32, vector<3xi32>
  }
  func.func @const_fold_scalar_bxor() -> i32 {
    %cst-1_i32 = spirv.Constant -1 : i32
    %cst-2147483648_i32 = spirv.Constant -2147483648 : i32
    %0 = spirv.BitwiseXor %cst-1_i32, %cst-2147483648_i32 : i32
    return %0 : i32
  }
  func.func @const_fold_vector_bxor() -> vector<3xi32> {
    %cst_vec_3xi32 = spirv.Constant dense<[42, -55, 127]> : vector<3xi32>
    %cst_vec_3xi32_0 = spirv.Constant dense<[-3, -15, 28]> : vector<3xi32>
    %0 = spirv.BitwiseXor %cst_vec_3xi32, %cst_vec_3xi32_0 : vector<3xi32>
    return %0 : vector<3xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, vector<3xi32>) -> (i32, vector<3xi32>), sym_name = "bitwise_xor_x_0"}> ({
  ^bb0(%arg2: i32, %arg3: vector<3xi32>):
    %8 = "spirv.Constant"() <{value = 0 : i32}> : () -> i32
    %9 = "spirv.Constant"() <{value = dense<0> : vector<3xi32>}> : () -> vector<3xi32>
    %10 = "spirv.BitwiseXor"(%arg2, %8) : (i32, i32) -> i32
    %11 = "spirv.BitwiseXor"(%arg3, %9) : (vector<3xi32>, vector<3xi32>) -> vector<3xi32>
    "func.return"(%10, %11) : (i32, vector<3xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, vector<3xi32>) -> (i32, vector<3xi32>), sym_name = "bitwise_xor_x_x"}> ({
  ^bb0(%arg0: i32, %arg1: vector<3xi32>):
    %6 = "spirv.BitwiseXor"(%arg0, %arg0) : (i32, i32) -> i32
    %7 = "spirv.BitwiseXor"(%arg1, %arg1) : (vector<3xi32>, vector<3xi32>) -> vector<3xi32>
    "func.return"(%6, %7) : (i32, vector<3xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> i32, sym_name = "const_fold_scalar_bxor"}> ({
    %3 = "spirv.Constant"() <{value = -1 : i32}> : () -> i32
    %4 = "spirv.Constant"() <{value = -2147483648 : i32}> : () -> i32
    %5 = "spirv.BitwiseXor"(%3, %4) : (i32, i32) -> i32
    "func.return"(%5) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<3xi32>, sym_name = "const_fold_vector_bxor"}> ({
    %0 = "spirv.Constant"() <{value = dense<[42, -55, 127]> : vector<3xi32>}> : () -> vector<3xi32>
    %1 = "spirv.Constant"() <{value = dense<[-3, -15, 28]> : vector<3xi32>}> : () -> vector<3xi32>
    %2 = "spirv.BitwiseXor"(%0, %1) : (vector<3xi32>, vector<3xi32>) -> vector<3xi32>
    "func.return"(%2) : (vector<3xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify bitwisexor_reject_verify_2 {
            input: r#"func.func @bitwise_xor_float(%arg0: f16, %arg1: f16) -> f16 {
  %0 = spirv.BitwiseXor %arg0, %arg1 : f16
  return %0 : f16
}
"#,
            error: r#"'spirv.BitwiseXor' op operand #0 must be 8/16/32/64-bit integer or fixed-length vector of 8/16/32/64-bit integer values of length 2/3/4/8/16 of ranks 1, but got 'f16'"#,
        }
    }
}
