#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Not`: Complement the bits of Operand.
///
/// Results are computed per component, and within each component, per bit.
///
/// Result Type must be a scalar or vector of integer type.
///
/// Operand's type  must be a scalar or vector of integer type.  It must
/// have the same number of components as Result Type.  The component width
/// must equal the component width in Result Type.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.Not %0 : i32
/// %3 = spirv.Not %1 : vector<4xi32>
/// ```
#[mlir::op(
    "spirv.Not",
    format = "$operand `:` type($operand) attr-dict",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameOperandsAndResultType,
        UsableInSpecConstantOp
    ),
    effects(),
    types(
        "operand" = Tp::Or(&[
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
pub struct NotOp<'a> {
    #[slot(result)]
    pub operand: ValueId,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept not_accept_0 {
            input: r#"func.func @not(%arg: i32) -> i32 {
  %0 = spirv.Not %arg : i32
  spirv.ReturnValue %0 : i32
}
"#,
            custom: r#"module {
  func.func @not(%arg0: i32) -> i32 {
    %0 = spirv.Not %arg0 : i32
    spirv.ReturnValue %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> i32, sym_name = "not"}> ({
  ^bb0(%arg0: i32):
    %0 = "spirv.Not"(%arg0) : (i32) -> i32
    "spirv.ReturnValue"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept not_accept_1 {
            input: r#"func.func @not_twice(%arg0 : i32) -> i32 {
  %0 = spirv.Not %arg0 : i32
  %1 = spirv.Not %0 : i32

  return %1 : i32
}

func.func @const_fold_scalar_not() -> (i32, i32, i32) {
  %c0 = spirv.Constant 0 : i32
  %c3 = spirv.Constant 3 : i32
  %cn3 = spirv.Constant -3 : i32

  %0 = spirv.Not %c0 : i32
  %1 = spirv.Not %c3 : i32
  %2 = spirv.Not %cn3 : i32

  return %0, %1, %2  : i32, i32, i32
}

func.func @const_fold_vector_not() -> vector<3xi32> {
  %cv = spirv.Constant dense<[-1, -4, 2]> : vector<3xi32>

  %0 = spirv.Not %cv : vector<3xi32>

  return %0 : vector<3xi32>
}
"#,
            custom: r#"module {
  func.func @not_twice(%arg0: i32) -> i32 {
    %0 = spirv.Not %arg0 : i32
    %1 = spirv.Not %0 : i32
    return %1 : i32
  }
  func.func @const_fold_scalar_not() -> (i32, i32, i32) {
    %cst0_i32 = spirv.Constant 0 : i32
    %cst3_i32 = spirv.Constant 3 : i32
    %cst-3_i32 = spirv.Constant -3 : i32
    %0 = spirv.Not %cst0_i32 : i32
    %1 = spirv.Not %cst3_i32 : i32
    %2 = spirv.Not %cst-3_i32 : i32
    return %0, %1, %2 : i32, i32, i32
  }
  func.func @const_fold_vector_not() -> vector<3xi32> {
    %cst_vec_3xi32 = spirv.Constant dense<[-1, -4, 2]> : vector<3xi32>
    %0 = spirv.Not %cst_vec_3xi32 : vector<3xi32>
    return %0 : vector<3xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> i32, sym_name = "not_twice"}> ({
  ^bb0(%arg0: i32):
    %8 = "spirv.Not"(%arg0) : (i32) -> i32
    %9 = "spirv.Not"(%8) : (i32) -> i32
    "func.return"(%9) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (i32, i32, i32), sym_name = "const_fold_scalar_not"}> ({
    %2 = "spirv.Constant"() <{value = 0 : i32}> : () -> i32
    %3 = "spirv.Constant"() <{value = 3 : i32}> : () -> i32
    %4 = "spirv.Constant"() <{value = -3 : i32}> : () -> i32
    %5 = "spirv.Not"(%2) : (i32) -> i32
    %6 = "spirv.Not"(%3) : (i32) -> i32
    %7 = "spirv.Not"(%4) : (i32) -> i32
    "func.return"(%5, %6, %7) : (i32, i32, i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<3xi32>, sym_name = "const_fold_vector_not"}> ({
    %0 = "spirv.Constant"() <{value = dense<[-1, -4, 2]> : vector<3xi32>}> : () -> vector<3xi32>
    %1 = "spirv.Not"(%0) : (vector<3xi32>) -> vector<3xi32>
    "func.return"(%1) : (vector<3xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
