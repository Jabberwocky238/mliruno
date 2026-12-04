#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.UGreaterThanEqual`: Unsigned-integer comparison if Operand 1 is greater than or equal to     Operand 2.
///
/// Result Type must be a scalar or vector of Boolean type.
///
/// The type of Operand 1 and Operand 2  must be a scalar or vector of
/// integer type.  They must have the same component width, and they must
/// have the same number of components as Result Type.
///
/// Results are computed per component.
///
/// #### Example:
///
/// ```mlir
/// %4 = spirv.UGreaterThanEqual %0, %1 : i32
/// %5 = spirv.UGreaterThanEqual %2, %3 : vector<4xi32>
/// ```
#[mlir::op(
    "spirv.UGreaterThanEqual",
    format = "$operand1 `,` $operand2 `:` type($operand1) attr-dict",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameOperandsAndResultShape,
        SameTypeOperands,
        UnsignedOp,
        UsableInSpecConstantOp
    ),
    effects(),
    kinds(results = [K::BoolLike]),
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
                Some(1),
                Some(Sign::Signless)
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
                Tp::Elem(&Tp::Int(
                    Some(1),
                    Some(Sign::Signless)
                )),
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
    matches("type of result to correspond to the `i1` equivalent of the operand" = With(
        "operand1",
        "result",
        Xf::I1Shape
    ))
)]
pub struct UGreaterThanEqualOp<'a> {
    #[slot(operand1_ty)]
    pub operand1: ValueId,
    #[slot(operand1_ty)]
    pub operand2: ValueId,
    pub operand1_ty: Type<'a>,
    #[dtype(i1 = operand1_ty)]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept ugreaterthanequal_accept_0 {
            input: r#"func.func @ugte_vector(%arg0: vector<4xi32>, %arg1: vector<4xi32>) -> vector<4xi1> {
  %0 = spirv.UGreaterThanEqual %arg0, %arg1 : vector<4xi32>
  return %0 : vector<4xi1>
}
"#,
            custom: r#"module {
  func.func @ugte_vector(%arg0: vector<4xi32>, %arg1: vector<4xi32>) -> vector<4xi1> {
    %0 = spirv.UGreaterThanEqual %arg0, %arg1 : vector<4xi32>
    return %0 : vector<4xi1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xi32>, vector<4xi32>) -> vector<4xi1>, sym_name = "ugte_vector"}> ({
  ^bb0(%arg0: vector<4xi32>, %arg1: vector<4xi32>):
    %0 = "spirv.UGreaterThanEqual"(%arg0, %arg1) : (vector<4xi32>, vector<4xi32>) -> vector<4xi1>
    "func.return"(%0) : (vector<4xi1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept ugreaterthanequal_accept_1 {
            input: r#"func.func @uge_same(%arg0 : i32, %arg1 : vector<3xi32>) -> (i1, vector<3xi1>) {
  %0 = spirv.UGreaterThanEqual %arg0, %arg0 : i32
  %1 = spirv.UGreaterThanEqual %arg1, %arg1 : vector<3xi32>

  return %0, %1 : i1, vector<3xi1>
}

func.func @const_fold_scalar_uge() -> (i1, i1) {
  %c4 = spirv.Constant 4 : i32
  %c5 = spirv.Constant 5 : i32
  %cn6 = spirv.Constant -6 : i32

  %0 = spirv.UGreaterThanEqual %c5, %cn6 : i32
  %1 = spirv.UGreaterThanEqual %c5, %c4 : i32

  return %0, %1 : i1, i1
}

func.func @const_fold_vector_uge() -> vector<3xi1> {
  %cv0 = spirv.Constant dense<[-1, -4, 3]> : vector<3xi32>
  %cv1 = spirv.Constant dense<[-1, -3, 2]> : vector<3xi32>

  %0 = spirv.UGreaterThanEqual %cv0, %cv1 : vector<3xi32>

  return %0 : vector<3xi1>
}
"#,
            custom: r#"module {
  func.func @uge_same(%arg0: i32, %arg1: vector<3xi32>) -> (i1, vector<3xi1>) {
    %0 = spirv.UGreaterThanEqual %arg0, %arg0 : i32
    %1 = spirv.UGreaterThanEqual %arg1, %arg1 : vector<3xi32>
    return %0, %1 : i1, vector<3xi1>
  }
  func.func @const_fold_scalar_uge() -> (i1, i1) {
    %cst4_i32 = spirv.Constant 4 : i32
    %cst5_i32 = spirv.Constant 5 : i32
    %cst-6_i32 = spirv.Constant -6 : i32
    %0 = spirv.UGreaterThanEqual %cst5_i32, %cst-6_i32 : i32
    %1 = spirv.UGreaterThanEqual %cst5_i32, %cst4_i32 : i32
    return %0, %1 : i1, i1
  }
  func.func @const_fold_vector_uge() -> vector<3xi1> {
    %cst_vec_3xi32 = spirv.Constant dense<[-1, -4, 3]> : vector<3xi32>
    %cst_vec_3xi32_0 = spirv.Constant dense<[-1, -3, 2]> : vector<3xi32>
    %0 = spirv.UGreaterThanEqual %cst_vec_3xi32, %cst_vec_3xi32_0 : vector<3xi32>
    return %0 : vector<3xi1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, vector<3xi32>) -> (i1, vector<3xi1>), sym_name = "uge_same"}> ({
  ^bb0(%arg0: i32, %arg1: vector<3xi32>):
    %8 = "spirv.UGreaterThanEqual"(%arg0, %arg0) : (i32, i32) -> i1
    %9 = "spirv.UGreaterThanEqual"(%arg1, %arg1) : (vector<3xi32>, vector<3xi32>) -> vector<3xi1>
    "func.return"(%8, %9) : (i1, vector<3xi1>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (i1, i1), sym_name = "const_fold_scalar_uge"}> ({
    %3 = "spirv.Constant"() <{value = 4 : i32}> : () -> i32
    %4 = "spirv.Constant"() <{value = 5 : i32}> : () -> i32
    %5 = "spirv.Constant"() <{value = -6 : i32}> : () -> i32
    %6 = "spirv.UGreaterThanEqual"(%4, %5) : (i32, i32) -> i1
    %7 = "spirv.UGreaterThanEqual"(%4, %3) : (i32, i32) -> i1
    "func.return"(%6, %7) : (i1, i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<3xi1>, sym_name = "const_fold_vector_uge"}> ({
    %0 = "spirv.Constant"() <{value = dense<[-1, -4, 3]> : vector<3xi32>}> : () -> vector<3xi32>
    %1 = "spirv.Constant"() <{value = dense<[-1, -3, 2]> : vector<3xi32>}> : () -> vector<3xi32>
    %2 = "spirv.UGreaterThanEqual"(%0, %1) : (vector<3xi32>, vector<3xi32>) -> vector<3xi1>
    "func.return"(%2) : (vector<3xi1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
