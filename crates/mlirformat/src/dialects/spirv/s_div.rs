#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.SDiv`: Signed-integer division of Operand 1 divided by Operand 2.
///
/// Result Type must be a scalar or vector of integer type.
///
/// The type of Operand 1 and Operand 2  must be a scalar or vector of
/// integer type.  They must have the same number of components as Result
/// Type. They must have the same component width as Result Type.
///
/// Results are computed per component.  The resulting value is undefined
/// if Operand 2 is 0.
///
/// #### Example:
///
/// ```mlir
/// %4 = spirv.SDiv %0, %1 : i32
/// %5 = spirv.SDiv %2, %3 : vector<4xi32>
///
/// ```
#[mlir::op(
    "spirv.SDiv",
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
            ]),
            Tp::Dialect("spirv.coopmatrix")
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
            ]),
            Tp::Dialect("spirv.coopmatrix")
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
            ]),
            Tp::Dialect("spirv.coopmatrix")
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
pub struct SDivOp<'a> {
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
        accept sdiv_accept_0 {
            input: r#"func.func @sdiv_scalar(%arg: i32) -> i32 {
  %0 = spirv.SDiv %arg, %arg : i32
  return %0 : i32
}
"#,
            custom: r#"module {
  func.func @sdiv_scalar(%arg0: i32) -> i32 {
    %0 = spirv.SDiv %arg0, %arg0 : i32
    return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> i32, sym_name = "sdiv_scalar"}> ({
  ^bb0(%arg0: i32):
    %0 = "spirv.SDiv"(%arg0, %arg0) : (i32, i32) -> i32
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sdiv_accept_1 {
            input: r#"func.func @sdiv_x_1(%arg0 : i32) -> i32 {
  %c1 = spirv.Constant 1  : i32
  %2 = spirv.SDiv %arg0, %c1: i32
  return %2 : i32
}

func.func @sdiv_div_0_or_overflow() -> (i32, i32) {

  %c0 = spirv.Constant 0 : i32
  %cn1 = spirv.Constant -1 : i32
  %min_i32 = spirv.Constant -2147483648 : i32

  %0 = spirv.SDiv %cn1, %c0 : i32
  %1 = spirv.SDiv %min_i32, %cn1 : i32
  return %0, %1 : i32, i32
}

func.func @const_fold_scalar_sdiv() -> (i32, i32, i32, i32) {
  %c56 = spirv.Constant 56 : i32
  %c7 = spirv.Constant 7 : i32
  %cn8 = spirv.Constant -8 : i32
  %c3 = spirv.Constant 3 : i32
  %cn3 = spirv.Constant -3 : i32

  %0 = spirv.SDiv %c56, %c7 : i32
  %1 = spirv.SDiv %c56, %cn8 : i32
  %2 = spirv.SDiv %cn8, %c3 : i32
  %3 = spirv.SDiv %c56, %cn3 : i32

  return %0, %1, %2, %3: i32, i32, i32, i32
}

func.func @const_fold_vector_sdiv() -> vector<3xi32> {

  %cv_num = spirv.Constant dense<[42, 24, -16]> : vector<3xi32>
  %cv_denom = spirv.Constant dense<[76, -24, 5]> : vector<3xi32>
  %0 = spirv.SDiv %cv_num, %cv_denom : vector<3xi32>

  return %0 : vector<3xi32>
}
"#,
            custom: r#"module {
  func.func @sdiv_x_1(%arg0: i32) -> i32 {
    %cst1_i32 = spirv.Constant 1 : i32
    %0 = spirv.SDiv %arg0, %cst1_i32 : i32
    return %0 : i32
  }
  func.func @sdiv_div_0_or_overflow() -> (i32, i32) {
    %cst0_i32 = spirv.Constant 0 : i32
    %cst-1_i32 = spirv.Constant -1 : i32
    %cst-2147483648_i32 = spirv.Constant -2147483648 : i32
    %0 = spirv.SDiv %cst-1_i32, %cst0_i32 : i32
    %1 = spirv.SDiv %cst-2147483648_i32, %cst-1_i32 : i32
    return %0, %1 : i32, i32
  }
  func.func @const_fold_scalar_sdiv() -> (i32, i32, i32, i32) {
    %cst56_i32 = spirv.Constant 56 : i32
    %cst7_i32 = spirv.Constant 7 : i32
    %cst-8_i32 = spirv.Constant -8 : i32
    %cst3_i32 = spirv.Constant 3 : i32
    %cst-3_i32 = spirv.Constant -3 : i32
    %0 = spirv.SDiv %cst56_i32, %cst7_i32 : i32
    %1 = spirv.SDiv %cst56_i32, %cst-8_i32 : i32
    %2 = spirv.SDiv %cst-8_i32, %cst3_i32 : i32
    %3 = spirv.SDiv %cst56_i32, %cst-3_i32 : i32
    return %0, %1, %2, %3 : i32, i32, i32, i32
  }
  func.func @const_fold_vector_sdiv() -> vector<3xi32> {
    %cst_vec_3xi32 = spirv.Constant dense<[42, 24, -16]> : vector<3xi32>
    %cst_vec_3xi32_0 = spirv.Constant dense<[76, -24, 5]> : vector<3xi32>
    %0 = spirv.SDiv %cst_vec_3xi32, %cst_vec_3xi32_0 : vector<3xi32>
    return %0 : vector<3xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> i32, sym_name = "sdiv_x_1"}> ({
  ^bb0(%arg0: i32):
    %17 = "spirv.Constant"() <{value = 1 : i32}> : () -> i32
    %18 = "spirv.SDiv"(%arg0, %17) : (i32, i32) -> i32
    "func.return"(%18) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (i32, i32), sym_name = "sdiv_div_0_or_overflow"}> ({
    %12 = "spirv.Constant"() <{value = 0 : i32}> : () -> i32
    %13 = "spirv.Constant"() <{value = -1 : i32}> : () -> i32
    %14 = "spirv.Constant"() <{value = -2147483648 : i32}> : () -> i32
    %15 = "spirv.SDiv"(%13, %12) : (i32, i32) -> i32
    %16 = "spirv.SDiv"(%14, %13) : (i32, i32) -> i32
    "func.return"(%15, %16) : (i32, i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (i32, i32, i32, i32), sym_name = "const_fold_scalar_sdiv"}> ({
    %3 = "spirv.Constant"() <{value = 56 : i32}> : () -> i32
    %4 = "spirv.Constant"() <{value = 7 : i32}> : () -> i32
    %5 = "spirv.Constant"() <{value = -8 : i32}> : () -> i32
    %6 = "spirv.Constant"() <{value = 3 : i32}> : () -> i32
    %7 = "spirv.Constant"() <{value = -3 : i32}> : () -> i32
    %8 = "spirv.SDiv"(%3, %4) : (i32, i32) -> i32
    %9 = "spirv.SDiv"(%3, %5) : (i32, i32) -> i32
    %10 = "spirv.SDiv"(%5, %6) : (i32, i32) -> i32
    %11 = "spirv.SDiv"(%3, %7) : (i32, i32) -> i32
    "func.return"(%8, %9, %10, %11) : (i32, i32, i32, i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<3xi32>, sym_name = "const_fold_vector_sdiv"}> ({
    %0 = "spirv.Constant"() <{value = dense<[42, 24, -16]> : vector<3xi32>}> : () -> vector<3xi32>
    %1 = "spirv.Constant"() <{value = dense<[76, -24, 5]> : vector<3xi32>}> : () -> vector<3xi32>
    %2 = "spirv.SDiv"(%0, %1) : (vector<3xi32>, vector<3xi32>) -> vector<3xi32>
    "func.return"(%2) : (vector<3xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
