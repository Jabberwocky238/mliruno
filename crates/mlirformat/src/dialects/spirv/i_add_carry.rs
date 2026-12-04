#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.IAddCarry`: Integer addition of Operand 1 and Operand 2, including the carry.
///
/// Result Type must be from OpTypeStruct.  The struct must have two
/// members, and the two members must be the same type.  The member type
/// must be a scalar or vector of integer type, whose Signedness operand is
/// 0.
///
/// Operand 1 and Operand 2 must have the same type as the members of Result
/// Type. These are consumed as unsigned integers.
///
///  Results are computed per component.
///
/// Member 0 of the result gets the low-order bits (full component width) of
/// the addition.
///
/// Member 1 of the result gets the high-order (carry) bit of the result of
/// the addition. That is, it gets the value 1 if the addition overflowed
/// the component width, and 0 otherwise.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.IAddCarry %0, %1 : !spirv.struct<(i32, i32)>
/// %2 = spirv.IAddCarry %0, %1 : !spirv.struct<(vector<2xi32>, vector<2xi32>)>
/// ```
///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "spirv.IAddCarry",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        IsCommutative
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
        "result" = Tp::Dialect("spirv.struct")
    )
)]
pub struct IAddCarryOp<'a> {
    #[slot(operand1_ty)]
    pub operand1: ValueId,
    #[slot(operand2_ty)]
    pub operand2: ValueId,
    pub operand1_ty: Type<'a>,
    pub operand2_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept iaddcarry_accept_0 {
            input: r#"func.func @iadd_carry_scalar(%arg: i32) -> !spirv.struct<(i32, i32)> {
  %0 = spirv.IAddCarry %arg, %arg : !spirv.struct<(i32, i32)>
  return %0 : !spirv.struct<(i32, i32)>
}

func.func @iadd_carry_vector(%arg: vector<3xi32>) -> !spirv.struct<(vector<3xi32>, vector<3xi32>)> {
  %0 = spirv.IAddCarry %arg, %arg : !spirv.struct<(vector<3xi32>, vector<3xi32>)>
  return %0 : !spirv.struct<(vector<3xi32>, vector<3xi32>)>
}
"#,
            custom: r#"module {
  func.func @iadd_carry_scalar(%arg0: i32) -> !spirv.struct<(i32, i32)> {
    %0 = spirv.IAddCarry %arg0, %arg0 : !spirv.struct<(i32, i32)>
    return %0 : !spirv.struct<(i32, i32)>
  }
  func.func @iadd_carry_vector(%arg0: vector<3xi32>) -> !spirv.struct<(vector<3xi32>, vector<3xi32>)> {
    %0 = spirv.IAddCarry %arg0, %arg0 : !spirv.struct<(vector<3xi32>, vector<3xi32>)>
    return %0 : !spirv.struct<(vector<3xi32>, vector<3xi32>)>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> !spirv.struct<(i32, i32)>, sym_name = "iadd_carry_scalar"}> ({
  ^bb0(%arg1: i32):
    %1 = "spirv.IAddCarry"(%arg1, %arg1) : (i32, i32) -> !spirv.struct<(i32, i32)>
    "func.return"(%1) : (!spirv.struct<(i32, i32)>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xi32>) -> !spirv.struct<(vector<3xi32>, vector<3xi32>)>, sym_name = "iadd_carry_vector"}> ({
  ^bb0(%arg0: vector<3xi32>):
    %0 = "spirv.IAddCarry"(%arg0, %arg0) : (vector<3xi32>, vector<3xi32>) -> !spirv.struct<(vector<3xi32>, vector<3xi32>)>
    "func.return"(%0) : (!spirv.struct<(vector<3xi32>, vector<3xi32>)>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept iaddcarry_accept_1 {
            input: r#"func.func @iaddcarry_x_0(%arg0 : i32) -> !spirv.struct<(i32, i32)> {
  %c0 = spirv.Constant 0 : i32
  %0 = spirv.IAddCarry %arg0, %c0 : !spirv.struct<(i32, i32)>

  return %0 : !spirv.struct<(i32, i32)>
}

func.func @const_fold_scalar_iaddcarry() -> (!spirv.struct<(i32, i32)>, !spirv.struct<(i32, i32)>) {
  %c5 = spirv.Constant 5 : i32
  %cn5 = spirv.Constant -5 : i32
  %cn8 = spirv.Constant -8 : i32

  %0 = spirv.IAddCarry %c5, %cn8 : !spirv.struct<(i32, i32)>
  %1 = spirv.IAddCarry %cn5, %cn8 : !spirv.struct<(i32, i32)>

  return %0, %1 : !spirv.struct<(i32, i32)>, !spirv.struct<(i32, i32)>
}

func.func @const_fold_vector_iaddcarry() -> !spirv.struct<(vector<3xi32>, vector<3xi32>)> {
  %v0 = spirv.Constant dense<[5, -3, -1]> : vector<3xi32>
  %v1 = spirv.Constant dense<[-8, -8, 1]> : vector<3xi32>

  %0 = spirv.IAddCarry %v0, %v1 : !spirv.struct<(vector<3xi32>, vector<3xi32>)>

  return %0 : !spirv.struct<(vector<3xi32>, vector<3xi32>)>
}
"#,
            custom: r#"module {
  func.func @iaddcarry_x_0(%arg0: i32) -> !spirv.struct<(i32, i32)> {
    %cst0_i32 = spirv.Constant 0 : i32
    %0 = spirv.IAddCarry %arg0, %cst0_i32 : !spirv.struct<(i32, i32)>
    return %0 : !spirv.struct<(i32, i32)>
  }
  func.func @const_fold_scalar_iaddcarry() -> (!spirv.struct<(i32, i32)>, !spirv.struct<(i32, i32)>) {
    %cst5_i32 = spirv.Constant 5 : i32
    %cst-5_i32 = spirv.Constant -5 : i32
    %cst-8_i32 = spirv.Constant -8 : i32
    %0 = spirv.IAddCarry %cst5_i32, %cst-8_i32 : !spirv.struct<(i32, i32)>
    %1 = spirv.IAddCarry %cst-5_i32, %cst-8_i32 : !spirv.struct<(i32, i32)>
    return %0, %1 : !spirv.struct<(i32, i32)>, !spirv.struct<(i32, i32)>
  }
  func.func @const_fold_vector_iaddcarry() -> !spirv.struct<(vector<3xi32>, vector<3xi32>)> {
    %cst_vec_3xi32 = spirv.Constant dense<[5, -3, -1]> : vector<3xi32>
    %cst_vec_3xi32_0 = spirv.Constant dense<[-8, -8, 1]> : vector<3xi32>
    %0 = spirv.IAddCarry %cst_vec_3xi32, %cst_vec_3xi32_0 : !spirv.struct<(vector<3xi32>, vector<3xi32>)>
    return %0 : !spirv.struct<(vector<3xi32>, vector<3xi32>)>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> !spirv.struct<(i32, i32)>, sym_name = "iaddcarry_x_0"}> ({
  ^bb0(%arg0: i32):
    %8 = "spirv.Constant"() <{value = 0 : i32}> : () -> i32
    %9 = "spirv.IAddCarry"(%arg0, %8) : (i32, i32) -> !spirv.struct<(i32, i32)>
    "func.return"(%9) : (!spirv.struct<(i32, i32)>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (!spirv.struct<(i32, i32)>, !spirv.struct<(i32, i32)>), sym_name = "const_fold_scalar_iaddcarry"}> ({
    %3 = "spirv.Constant"() <{value = 5 : i32}> : () -> i32
    %4 = "spirv.Constant"() <{value = -5 : i32}> : () -> i32
    %5 = "spirv.Constant"() <{value = -8 : i32}> : () -> i32
    %6 = "spirv.IAddCarry"(%3, %5) : (i32, i32) -> !spirv.struct<(i32, i32)>
    %7 = "spirv.IAddCarry"(%4, %5) : (i32, i32) -> !spirv.struct<(i32, i32)>
    "func.return"(%6, %7) : (!spirv.struct<(i32, i32)>, !spirv.struct<(i32, i32)>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> !spirv.struct<(vector<3xi32>, vector<3xi32>)>, sym_name = "const_fold_vector_iaddcarry"}> ({
    %0 = "spirv.Constant"() <{value = dense<[5, -3, -1]> : vector<3xi32>}> : () -> vector<3xi32>
    %1 = "spirv.Constant"() <{value = dense<[-8, -8, 1]> : vector<3xi32>}> : () -> vector<3xi32>
    %2 = "spirv.IAddCarry"(%0, %1) : (vector<3xi32>, vector<3xi32>) -> !spirv.struct<(vector<3xi32>, vector<3xi32>)>
    "func.return"(%2) : (!spirv.struct<(vector<3xi32>, vector<3xi32>)>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify iaddcarry_reject_verify_2 {
            input: r#"func.func @iadd_carry(%arg: i32) -> !spirv.struct<(i32)> {
  %0 = "spirv.IAddCarry"(%arg, %arg): (i32, i32) -> !spirv.struct<(i32)>
  return %0 : !spirv.struct<(i32)>
}
"#,
            error: r#"'spirv.IAddCarry' op expected result struct type containing two members"#,
        }
        reject_verify iaddcarry_reject_verify_3 {
            input: r#"func.func @iadd_carry(%arg: i32) -> !spirv.struct<(i32, i64)> {
  %0 = "spirv.IAddCarry"(%arg, %arg): (i32, i32) -> !spirv.struct<(i32, i64)>
  return %0 : !spirv.struct<(i32, i64)>
}
"#,
            error: r#"'spirv.IAddCarry' op expected all operand types and struct member types are the same"#,
        }
    }
}
