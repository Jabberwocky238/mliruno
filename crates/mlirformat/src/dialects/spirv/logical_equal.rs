#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.LogicalEqual`: Result is true if Operand 1 and Operand 2 have the same value. Result is     false if Operand 1 and Operand 2 have different values.
///
/// Result Type must be a scalar or vector of Boolean type.
///
/// The type of Operand 1 must be the same as Result Type.
///
/// The type of Operand 2 must be the same as Result Type.
///
/// Results are computed per component.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.LogicalEqual %0, %1 : i1
/// %2 = spirv.LogicalEqual %0, %1 : vector<4xi1>
/// ```
#[mlir::op(
    "spirv.LogicalEqual",
    format = "$operand1 `,` $operand2 `:` type($operand1) attr-dict",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        IsCommutative,
        SameOperandsAndResultShape,
        SameTypeOperands,
        UsableInSpecConstantOp
    ),
    effects(),
    kinds(
        operands = [
            K::BoolLike,
            K::BoolLike
        ],
        results = [K::BoolLike]
    ),
    types(
        "operand1" = Tp::Or(&[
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
        ]),
        "operand2" = Tp::Or(&[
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
pub struct LogicalEqualOp<'a> {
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
        accept logicalequal_accept_0 {
            input: r#"func.func @convert_logical_not_to_logical_not_equal(%arg0: vector<3xi1>, %arg1: vector<3xi1>) -> vector<3xi1> {
  %2 = spirv.LogicalEqual %arg0, %arg1 : vector<3xi1>
  %3 = spirv.LogicalNot %2 : vector<3xi1>
  spirv.ReturnValue %3 : vector<3xi1>
}
"#,
            custom: r#"module {
  func.func @convert_logical_not_to_logical_not_equal(%arg0: vector<3xi1>, %arg1: vector<3xi1>) -> vector<3xi1> {
    %0 = spirv.LogicalEqual %arg0, %arg1 : vector<3xi1>
    %1 = spirv.LogicalNot %0 : vector<3xi1>
    spirv.ReturnValue %1 : vector<3xi1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<3xi1>, vector<3xi1>) -> vector<3xi1>, sym_name = "convert_logical_not_to_logical_not_equal"}> ({
  ^bb0(%arg0: vector<3xi1>, %arg1: vector<3xi1>):
    %0 = "spirv.LogicalEqual"(%arg0, %arg1) : (vector<3xi1>, vector<3xi1>) -> vector<3xi1>
    %1 = "spirv.LogicalNot"(%0) : (vector<3xi1>) -> vector<3xi1>
    "spirv.ReturnValue"(%1) : (vector<3xi1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept logicalequal_accept_1 {
            input: r#"func.func @logical_equal_same(%arg0 : i1, %arg1 : vector<3xi1>) -> (i1, vector<3xi1>) {

  %0 = spirv.LogicalEqual %arg0, %arg0 : i1
  %1 = spirv.LogicalEqual %arg1, %arg1 : vector<3xi1>
  return %0, %1 : i1, vector<3xi1>
}

func.func @const_fold_scalar_logical_equal() -> (i1, i1) {
  %true = spirv.Constant true
  %false = spirv.Constant false

  %0 = spirv.LogicalEqual %true, %false : i1
  %1 = spirv.LogicalEqual %false, %false : i1

  return %0, %1 : i1, i1
}

func.func @const_fold_vector_logical_equal() -> vector<3xi1> {
  %cv0 = spirv.Constant dense<[true, false, true]> : vector<3xi1>
  %cv1 = spirv.Constant dense<[true, false, false]> : vector<3xi1>

  %0 = spirv.LogicalEqual %cv0, %cv1 : vector<3xi1>

  return %0 : vector<3xi1>
}
"#,
            custom: r#"module {
  func.func @logical_equal_same(%arg0: i1, %arg1: vector<3xi1>) -> (i1, vector<3xi1>) {
    %0 = spirv.LogicalEqual %arg0, %arg0 : i1
    %1 = spirv.LogicalEqual %arg1, %arg1 : vector<3xi1>
    return %0, %1 : i1, vector<3xi1>
  }
  func.func @const_fold_scalar_logical_equal() -> (i1, i1) {
    %true = spirv.Constant true
    %false = spirv.Constant false
    %0 = spirv.LogicalEqual %true, %false : i1
    %1 = spirv.LogicalEqual %false, %false : i1
    return %0, %1 : i1, i1
  }
  func.func @const_fold_vector_logical_equal() -> vector<3xi1> {
    %cst_vec_3xi1 = spirv.Constant dense<[true, false, true]> : vector<3xi1>
    %cst_vec_3xi1_0 = spirv.Constant dense<[true, false, false]> : vector<3xi1>
    %0 = spirv.LogicalEqual %cst_vec_3xi1, %cst_vec_3xi1_0 : vector<3xi1>
    return %0 : vector<3xi1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1, vector<3xi1>) -> (i1, vector<3xi1>), sym_name = "logical_equal_same"}> ({
  ^bb0(%arg0: i1, %arg1: vector<3xi1>):
    %7 = "spirv.LogicalEqual"(%arg0, %arg0) : (i1, i1) -> i1
    %8 = "spirv.LogicalEqual"(%arg1, %arg1) : (vector<3xi1>, vector<3xi1>) -> vector<3xi1>
    "func.return"(%7, %8) : (i1, vector<3xi1>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (i1, i1), sym_name = "const_fold_scalar_logical_equal"}> ({
    %3 = "spirv.Constant"() <{value = true}> : () -> i1
    %4 = "spirv.Constant"() <{value = false}> : () -> i1
    %5 = "spirv.LogicalEqual"(%3, %4) : (i1, i1) -> i1
    %6 = "spirv.LogicalEqual"(%4, %4) : (i1, i1) -> i1
    "func.return"(%5, %6) : (i1, i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<3xi1>, sym_name = "const_fold_vector_logical_equal"}> ({
    %0 = "spirv.Constant"() <{value = dense<[true, false, true]> : vector<3xi1>}> : () -> vector<3xi1>
    %1 = "spirv.Constant"() <{value = dense<[true, false, false]> : vector<3xi1>}> : () -> vector<3xi1>
    %2 = "spirv.LogicalEqual"(%0, %1) : (vector<3xi1>, vector<3xi1>) -> vector<3xi1>
    "func.return"(%2) : (vector<3xi1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
