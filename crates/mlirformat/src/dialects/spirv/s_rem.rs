#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.SRem`: Signed remainder operation for the remainder whose sign matches the sign     of Operand 1.
///
/// Result Type must be a scalar or vector of integer type.
///
/// The type of Operand 1 and Operand 2  must be a scalar or vector of
/// integer type.  They must have the same number of components as Result
/// Type. They must have the same component width as Result Type.
///
/// Results are computed per component.  The resulting value is undefined
/// if Operand 2 is 0.  Otherwise, the result is the remainder r of Operand
/// 1 divided by Operand 2 where if r ≠ 0, the sign of r is the same as the
/// sign of Operand 1.
///
/// #### Example:
///
/// ```mlir
/// %4 = spirv.SRem %0, %1 : i32
/// %5 = spirv.SRem %2, %3 : vector<4xi32>
///
/// ```
#[mlir::op(
    "spirv.SRem",
    format = "$operand1 `,` $operand2 attr-dict `:` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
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
    matches("all of {operand1, operand2, result} have same type" = Same(
        What::Type,
        &[
            "operand1",
            "operand2",
            "result"
        ]
    ))
)]
pub struct SRemOp<'a> {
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
        accept srem_accept_0 {
            input: r#"func.func @srem_scalar(%arg: i32) -> i32 {
  %0 = spirv.SRem %arg, %arg : i32
  return %0 : i32
}
"#,
            custom: r#"module {
  func.func @srem_scalar(%arg0: i32) -> i32 {
    %0 = spirv.SRem %arg0, %arg0 : i32
    return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> i32, sym_name = "srem_scalar"}> ({
  ^bb0(%arg0: i32):
    %0 = "spirv.SRem"(%arg0, %arg0) : (i32, i32) -> i32
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept srem_accept_1 {
            input: r#"func.func @srem_x_1(%arg0: i32, %arg1: vector<3xi32>) -> (i32, vector<3xi32>) {
  %c1 = spirv.Constant 1 : i32
  %cv1 = spirv.Constant dense<1> : vector<3xi32>
  %0 = spirv.SRem %arg0, %c1: i32
  %1 = spirv.SRem %arg1, %cv1: vector<3xi32>

  return %0, %1 : i32, vector<3xi32>
}

func.func @srem_div_0_or_overflow() -> (i32, i32) {
  %c0 = spirv.Constant 0 : i32
  %cn1 = spirv.Constant -1 : i32
  %min_i32 = spirv.Constant -2147483648 : i32

  %0 = spirv.SRem %cn1, %c0 : i32
  %1 = spirv.SRem %min_i32, %cn1 : i32
  return %0, %1 : i32, i32
}

func.func @const_fold_scalar_srem() -> (i32, i32, i32, i32, i32) {
  %c56 = spirv.Constant 56 : i32
  %c7 = spirv.Constant 7 : i32
  %cn8 = spirv.Constant -8 : i32
  %c3 = spirv.Constant 3 : i32
  %cn3 = spirv.Constant -3 : i32

  %0 = spirv.SRem %c56, %c7 : i32
  %1 = spirv.SRem %c56, %cn8 : i32
  %2 = spirv.SRem %c56, %c3 : i32
  %3 = spirv.SRem %cn3, %c56 : i32
  %4 = spirv.SRem %c7, %cn3 : i32
  return %0, %1, %2, %3, %4 : i32, i32, i32, i32, i32
}
"#,
            custom: r#"module {
  func.func @srem_x_1(%arg0: i32, %arg1: vector<3xi32>) -> (i32, vector<3xi32>) {
    %cst1_i32 = spirv.Constant 1 : i32
    %cst_vec_3xi32 = spirv.Constant dense<1> : vector<3xi32>
    %0 = spirv.SRem %arg0, %cst1_i32 : i32
    %1 = spirv.SRem %arg1, %cst_vec_3xi32 : vector<3xi32>
    return %0, %1 : i32, vector<3xi32>
  }
  func.func @srem_div_0_or_overflow() -> (i32, i32) {
    %cst0_i32 = spirv.Constant 0 : i32
    %cst-1_i32 = spirv.Constant -1 : i32
    %cst-2147483648_i32 = spirv.Constant -2147483648 : i32
    %0 = spirv.SRem %cst-1_i32, %cst0_i32 : i32
    %1 = spirv.SRem %cst-2147483648_i32, %cst-1_i32 : i32
    return %0, %1 : i32, i32
  }
  func.func @const_fold_scalar_srem() -> (i32, i32, i32, i32, i32) {
    %cst56_i32 = spirv.Constant 56 : i32
    %cst7_i32 = spirv.Constant 7 : i32
    %cst-8_i32 = spirv.Constant -8 : i32
    %cst3_i32 = spirv.Constant 3 : i32
    %cst-3_i32 = spirv.Constant -3 : i32
    %0 = spirv.SRem %cst56_i32, %cst7_i32 : i32
    %1 = spirv.SRem %cst56_i32, %cst-8_i32 : i32
    %2 = spirv.SRem %cst56_i32, %cst3_i32 : i32
    %3 = spirv.SRem %cst-3_i32, %cst56_i32 : i32
    %4 = spirv.SRem %cst7_i32, %cst-3_i32 : i32
    return %0, %1, %2, %3, %4 : i32, i32, i32, i32, i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, vector<3xi32>) -> (i32, vector<3xi32>), sym_name = "srem_x_1"}> ({
  ^bb0(%arg0: i32, %arg1: vector<3xi32>):
    %15 = "spirv.Constant"() <{value = 1 : i32}> : () -> i32
    %16 = "spirv.Constant"() <{value = dense<1> : vector<3xi32>}> : () -> vector<3xi32>
    %17 = "spirv.SRem"(%arg0, %15) : (i32, i32) -> i32
    %18 = "spirv.SRem"(%arg1, %16) : (vector<3xi32>, vector<3xi32>) -> vector<3xi32>
    "func.return"(%17, %18) : (i32, vector<3xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (i32, i32), sym_name = "srem_div_0_or_overflow"}> ({
    %10 = "spirv.Constant"() <{value = 0 : i32}> : () -> i32
    %11 = "spirv.Constant"() <{value = -1 : i32}> : () -> i32
    %12 = "spirv.Constant"() <{value = -2147483648 : i32}> : () -> i32
    %13 = "spirv.SRem"(%11, %10) : (i32, i32) -> i32
    %14 = "spirv.SRem"(%12, %11) : (i32, i32) -> i32
    "func.return"(%13, %14) : (i32, i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (i32, i32, i32, i32, i32), sym_name = "const_fold_scalar_srem"}> ({
    %0 = "spirv.Constant"() <{value = 56 : i32}> : () -> i32
    %1 = "spirv.Constant"() <{value = 7 : i32}> : () -> i32
    %2 = "spirv.Constant"() <{value = -8 : i32}> : () -> i32
    %3 = "spirv.Constant"() <{value = 3 : i32}> : () -> i32
    %4 = "spirv.Constant"() <{value = -3 : i32}> : () -> i32
    %5 = "spirv.SRem"(%0, %1) : (i32, i32) -> i32
    %6 = "spirv.SRem"(%0, %2) : (i32, i32) -> i32
    %7 = "spirv.SRem"(%0, %3) : (i32, i32) -> i32
    %8 = "spirv.SRem"(%4, %0) : (i32, i32) -> i32
    %9 = "spirv.SRem"(%1, %4) : (i32, i32) -> i32
    "func.return"(%5, %6, %7, %8, %9) : (i32, i32, i32, i32, i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify srem_reject_verify_2 {
            input: r#"spirv.func @srem(%a: !spirv.coopmatrix<2x2xi32, Subgroup, MatrixA>, %b: !spirv.coopmatrix<2x2xi32, Subgroup, MatrixA>) "None" {
  %p = spirv.SRem %a, %b : !spirv.coopmatrix<2x2xi32, Subgroup, MatrixA>
  spirv.Return
}
"#,
            error: r#"'spirv.SRem' op operand #0 must be 8/16/32/64-bit integer or fixed-length vector of 8/16/32/64-bit integer values of length 2/3/4/8/16 of ranks 1, but got '!spirv.coopmatrix<2x2xi32, Subgroup, MatrixA>'"#,
        }
    }
}
