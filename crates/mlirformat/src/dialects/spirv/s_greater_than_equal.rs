#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.SGreaterThanEqual`: Signed-integer comparison if Operand 1 is greater than or equal to     Operand 2.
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
/// %4 = spirv.SGreaterThanEqual %0, %1 : i32
/// %5 = spirv.SGreaterThanEqual %2, %3 : vector<4xi32>
/// ```
#[mlir::op(
    "spirv.SGreaterThanEqual",
    format = "$operand1 `,` $operand2 `:` type($operand1) attr-dict",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameOperandsAndResultShape,
        SameTypeOperands,
        SignedOp,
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
pub struct SGreaterThanEqualOp<'a> {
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
        accept sgreaterthanequal_accept_0 {
            input: r#"func.func @sge_vector(%arg0: vector<4xi32>, %arg1: vector<4xi32>) -> vector<4xi1> {
  %0 = spirv.SGreaterThanEqual %arg0, %arg1 : vector<4xi32>
  return %0 : vector<4xi1>
}
"#,
            custom: r#"module {
  func.func @sge_vector(%arg0: vector<4xi32>, %arg1: vector<4xi32>) -> vector<4xi1> {
    %0 = spirv.SGreaterThanEqual %arg0, %arg1 : vector<4xi32>
    return %0 : vector<4xi1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xi32>, vector<4xi32>) -> vector<4xi1>, sym_name = "sge_vector"}> ({
  ^bb0(%arg0: vector<4xi32>, %arg1: vector<4xi32>):
    %0 = "spirv.SGreaterThanEqual"(%arg0, %arg1) : (vector<4xi32>, vector<4xi32>) -> vector<4xi1>
    "func.return"(%0) : (vector<4xi1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sgreaterthanequal_accept_1 {
            input: r#"func.func @sge_same(%arg0 : i32, %arg1 : vector<3xi32>) -> (i1, vector<3xi1>) {
  %0 = spirv.SGreaterThanEqual %arg0, %arg0 : i32
  %1 = spirv.SGreaterThanEqual %arg1, %arg1 : vector<3xi32>

  return %0, %1 : i1, vector<3xi1>
}

func.func @const_fold_scalar_sge() -> (i1, i1) {
  %c4 = spirv.Constant 4 : i32
  %c5 = spirv.Constant 5 : i32
  %c6 = spirv.Constant 6 : i32

  %0 = spirv.SGreaterThanEqual %c5, %c6 : i32
  %1 = spirv.SGreaterThanEqual %c5, %c4 : i32

  return %0, %1 : i1, i1
}

func.func @const_fold_vector_sge() -> vector<3xi1> {
  %cv0 = spirv.Constant dense<[-1, -4, 3]> : vector<3xi32>
  %cv1 = spirv.Constant dense<[-1, -3, 2]> : vector<3xi32>

  %0 = spirv.SGreaterThanEqual %cv0, %cv1 : vector<3xi32>

  return %0 : vector<3xi1>
}
"#,
            custom: r#"module {
  func.func @sge_same(%arg0: i32, %arg1: vector<3xi32>) -> (i1, vector<3xi1>) {
    %0 = spirv.SGreaterThanEqual %arg0, %arg0 : i32
    %1 = spirv.SGreaterThanEqual %arg1, %arg1 : vector<3xi32>
    return %0, %1 : i1, vector<3xi1>
  }
  func.func @const_fold_scalar_sge() -> (i1, i1) {
    %cst4_i32 = spirv.Constant 4 : i32
    %cst5_i32 = spirv.Constant 5 : i32
    %cst6_i32 = spirv.Constant 6 : i32
    %0 = spirv.SGreaterThanEqual %cst5_i32, %cst6_i32 : i32
    %1 = spirv.SGreaterThanEqual %cst5_i32, %cst4_i32 : i32
    return %0, %1 : i1, i1
  }
  func.func @const_fold_vector_sge() -> vector<3xi1> {
    %cst_vec_3xi32 = spirv.Constant dense<[-1, -4, 3]> : vector<3xi32>
    %cst_vec_3xi32_0 = spirv.Constant dense<[-1, -3, 2]> : vector<3xi32>
    %0 = spirv.SGreaterThanEqual %cst_vec_3xi32, %cst_vec_3xi32_0 : vector<3xi32>
    return %0 : vector<3xi1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, vector<3xi32>) -> (i1, vector<3xi1>), sym_name = "sge_same"}> ({
  ^bb0(%arg0: i32, %arg1: vector<3xi32>):
    %8 = "spirv.SGreaterThanEqual"(%arg0, %arg0) : (i32, i32) -> i1
    %9 = "spirv.SGreaterThanEqual"(%arg1, %arg1) : (vector<3xi32>, vector<3xi32>) -> vector<3xi1>
    "func.return"(%8, %9) : (i1, vector<3xi1>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (i1, i1), sym_name = "const_fold_scalar_sge"}> ({
    %3 = "spirv.Constant"() <{value = 4 : i32}> : () -> i32
    %4 = "spirv.Constant"() <{value = 5 : i32}> : () -> i32
    %5 = "spirv.Constant"() <{value = 6 : i32}> : () -> i32
    %6 = "spirv.SGreaterThanEqual"(%4, %5) : (i32, i32) -> i1
    %7 = "spirv.SGreaterThanEqual"(%4, %3) : (i32, i32) -> i1
    "func.return"(%6, %7) : (i1, i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<3xi1>, sym_name = "const_fold_vector_sge"}> ({
    %0 = "spirv.Constant"() <{value = dense<[-1, -4, 3]> : vector<3xi32>}> : () -> vector<3xi32>
    %1 = "spirv.Constant"() <{value = dense<[-1, -3, 2]> : vector<3xi32>}> : () -> vector<3xi32>
    %2 = "spirv.SGreaterThanEqual"(%0, %1) : (vector<3xi32>, vector<3xi32>) -> vector<3xi1>
    "func.return"(%2) : (vector<3xi1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
