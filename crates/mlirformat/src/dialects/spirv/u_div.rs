#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.UDiv`: Unsigned-integer division of Operand 1 divided by Operand 2.
///
/// Result Type must be a scalar or vector of integer type, whose Signedness
/// operand is 0.
///
/// The types of Operand 1 and Operand 2 both must be the same as Result
/// Type.
///
/// Results are computed per component.  The resulting value is undefined
/// if Operand 2 is 0.
///
/// #### Example:
///
/// ```mlir
/// %4 = spirv.UDiv %0, %1 : i32
/// %5 = spirv.UDiv %2, %3 : vector<4xi32>
/// ```
#[mlir::op(
    "spirv.UDiv",
    format = "$operand1 `,` $operand2 attr-dict `:` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        UnsignedOp,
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
pub struct UDivOp<'a> {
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
        accept udiv_accept_0 {
            input: r#"func.func @udiv_scalar(%arg: i32) -> i32 {
  %0 = spirv.UDiv %arg, %arg : i32
  return %0 : i32
}
"#,
            custom: r#"module {
  func.func @udiv_scalar(%arg0: i32) -> i32 {
    %0 = spirv.UDiv %arg0, %arg0 : i32
    return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> i32, sym_name = "udiv_scalar"}> ({
  ^bb0(%arg0: i32):
    %0 = "spirv.UDiv"(%arg0, %arg0) : (i32, i32) -> i32
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept udiv_accept_1 {
            input: r#"func.func @udiv_x_1(%arg0 : i32) -> i32 {
  %c1 = spirv.Constant 1  : i32
  %2 = spirv.UDiv %arg0, %c1: i32
  return %2 : i32
}

func.func @udiv_div_0() -> i32 {
  %c0 = spirv.Constant 0 : i32
  %cn1 = spirv.Constant -1 : i32

  %0 = spirv.UDiv %cn1, %c0 : i32
  return %0 : i32
}

func.func @const_fold_scalar_udiv() -> (i32, i32, i32) {
  %c56 = spirv.Constant 56 : i32
  %c7 = spirv.Constant 7 : i32
  %cn8 = spirv.Constant -8 : i32
  %c3 = spirv.Constant 3 : i32

  %0 = spirv.UDiv %c56, %c7 : i32
  %1 = spirv.UDiv %cn8, %c3 : i32
  %2 = spirv.UDiv %c56, %cn8 : i32

  return %0, %1, %2 : i32, i32, i32
}
"#,
            custom: r#"module {
  func.func @udiv_x_1(%arg0: i32) -> i32 {
    %cst1_i32 = spirv.Constant 1 : i32
    %0 = spirv.UDiv %arg0, %cst1_i32 : i32
    return %0 : i32
  }
  func.func @udiv_div_0() -> i32 {
    %cst0_i32 = spirv.Constant 0 : i32
    %cst-1_i32 = spirv.Constant -1 : i32
    %0 = spirv.UDiv %cst-1_i32, %cst0_i32 : i32
    return %0 : i32
  }
  func.func @const_fold_scalar_udiv() -> (i32, i32, i32) {
    %cst56_i32 = spirv.Constant 56 : i32
    %cst7_i32 = spirv.Constant 7 : i32
    %cst-8_i32 = spirv.Constant -8 : i32
    %cst3_i32 = spirv.Constant 3 : i32
    %0 = spirv.UDiv %cst56_i32, %cst7_i32 : i32
    %1 = spirv.UDiv %cst-8_i32, %cst3_i32 : i32
    %2 = spirv.UDiv %cst56_i32, %cst-8_i32 : i32
    return %0, %1, %2 : i32, i32, i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> i32, sym_name = "udiv_x_1"}> ({
  ^bb0(%arg0: i32):
    %10 = "spirv.Constant"() <{value = 1 : i32}> : () -> i32
    %11 = "spirv.UDiv"(%arg0, %10) : (i32, i32) -> i32
    "func.return"(%11) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> i32, sym_name = "udiv_div_0"}> ({
    %7 = "spirv.Constant"() <{value = 0 : i32}> : () -> i32
    %8 = "spirv.Constant"() <{value = -1 : i32}> : () -> i32
    %9 = "spirv.UDiv"(%8, %7) : (i32, i32) -> i32
    "func.return"(%9) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (i32, i32, i32), sym_name = "const_fold_scalar_udiv"}> ({
    %0 = "spirv.Constant"() <{value = 56 : i32}> : () -> i32
    %1 = "spirv.Constant"() <{value = 7 : i32}> : () -> i32
    %2 = "spirv.Constant"() <{value = -8 : i32}> : () -> i32
    %3 = "spirv.Constant"() <{value = 3 : i32}> : () -> i32
    %4 = "spirv.UDiv"(%0, %1) : (i32, i32) -> i32
    %5 = "spirv.UDiv"(%2, %3) : (i32, i32) -> i32
    %6 = "spirv.UDiv"(%0, %2) : (i32, i32) -> i32
    "func.return"(%4, %5, %6) : (i32, i32, i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
