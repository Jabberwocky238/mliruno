#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.SNegate`: Signed-integer subtract of Operand from zero.
///
/// Result Type must be a scalar or vector of integer type.
///
/// Operand's type  must be a scalar or vector of integer type.  It must
/// have the same number of components as Result Type.  The component width
/// must equal the component width in Result Type.
///
///  Results are computed per component.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %1 = spirv.SNegate %0 : i32
/// %3 = spirv.SNegate %2 : vector<4xi32>
/// ```
#[mlir::op(
    "spirv.SNegate",
    format = "$operand attr-dict `:` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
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
    matches("all of {operand, result} have same type" = Same(
        What::Type,
        &[
            "operand",
            "result"
        ]
    ))
)]
pub struct SNegateOp<'a> {
    #[slot(result)]
    pub operand: ValueId,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept snegate_accept_0 {
            input: r#"func.func @snegate_scalar(%arg: i32) -> i32 {
  %0 = spirv.SNegate %arg : i32
  return %0 : i32
}
"#,
            custom: r#"module {
  func.func @snegate_scalar(%arg0: i32) -> i32 {
    %0 = spirv.SNegate %arg0 : i32
    return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> i32, sym_name = "snegate_scalar"}> ({
  ^bb0(%arg0: i32):
    %0 = "spirv.SNegate"(%arg0) : (i32) -> i32
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept snegate_accept_1 {
            input: r#"func.func @snegate_twice(%arg0 : i32) -> i32 {
  %0 = spirv.SNegate %arg0 : i32
  %1 = spirv.SNegate %0 : i32

  return %1 : i32
}

func.func @snegate_min() -> (i8, i8) {
  %cmin = spirv.Constant -128 : i8

  %0 = spirv.SNegate %cmin : i8
  %1 = spirv.SNegate %0 : i8

  return %0, %1 : i8, i8
}

func.func @const_fold_scalar_snegate() -> (i32, i32, i32) {
  %c0 = spirv.Constant 0 : i32
  %c3 = spirv.Constant 3 : i32
  %cn3 = spirv.Constant -3 : i32

  %0 = spirv.SNegate %c0 : i32
  %1 = spirv.SNegate %c3 : i32
  %2 = spirv.SNegate %cn3 : i32

  return %0, %1, %2  : i32, i32, i32
}

func.func @const_fold_vector_snegate() -> vector<3xi32> {
  %cv = spirv.Constant dense<[0, -3, 3]> : vector<3xi32>
  %0 = spirv.SNegate %cv : vector<3xi32>
  return %0  : vector<3xi32>
}
"#,
            custom: r#"module {
  func.func @snegate_twice(%arg0: i32) -> i32 {
    %0 = spirv.SNegate %arg0 : i32
    %1 = spirv.SNegate %0 : i32
    return %1 : i32
  }
  func.func @snegate_min() -> (i8, i8) {
    %cst-128_i8 = spirv.Constant -128 : i8
    %0 = spirv.SNegate %cst-128_i8 : i8
    %1 = spirv.SNegate %0 : i8
    return %0, %1 : i8, i8
  }
  func.func @const_fold_scalar_snegate() -> (i32, i32, i32) {
    %cst0_i32 = spirv.Constant 0 : i32
    %cst3_i32 = spirv.Constant 3 : i32
    %cst-3_i32 = spirv.Constant -3 : i32
    %0 = spirv.SNegate %cst0_i32 : i32
    %1 = spirv.SNegate %cst3_i32 : i32
    %2 = spirv.SNegate %cst-3_i32 : i32
    return %0, %1, %2 : i32, i32, i32
  }
  func.func @const_fold_vector_snegate() -> vector<3xi32> {
    %cst_vec_3xi32 = spirv.Constant dense<[0, -3, 3]> : vector<3xi32>
    %0 = spirv.SNegate %cst_vec_3xi32 : vector<3xi32>
    return %0 : vector<3xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> i32, sym_name = "snegate_twice"}> ({
  ^bb0(%arg0: i32):
    %11 = "spirv.SNegate"(%arg0) : (i32) -> i32
    %12 = "spirv.SNegate"(%11) : (i32) -> i32
    "func.return"(%12) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (i8, i8), sym_name = "snegate_min"}> ({
    %8 = "spirv.Constant"() <{value = -128 : i8}> : () -> i8
    %9 = "spirv.SNegate"(%8) : (i8) -> i8
    %10 = "spirv.SNegate"(%9) : (i8) -> i8
    "func.return"(%9, %10) : (i8, i8) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (i32, i32, i32), sym_name = "const_fold_scalar_snegate"}> ({
    %2 = "spirv.Constant"() <{value = 0 : i32}> : () -> i32
    %3 = "spirv.Constant"() <{value = 3 : i32}> : () -> i32
    %4 = "spirv.Constant"() <{value = -3 : i32}> : () -> i32
    %5 = "spirv.SNegate"(%2) : (i32) -> i32
    %6 = "spirv.SNegate"(%3) : (i32) -> i32
    %7 = "spirv.SNegate"(%4) : (i32) -> i32
    "func.return"(%5, %6, %7) : (i32, i32, i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<3xi32>, sym_name = "const_fold_vector_snegate"}> ({
    %0 = "spirv.Constant"() <{value = dense<[0, -3, 3]> : vector<3xi32>}> : () -> vector<3xi32>
    %1 = "spirv.SNegate"(%0) : (vector<3xi32>) -> vector<3xi32>
    "func.return"(%1) : (vector<3xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
