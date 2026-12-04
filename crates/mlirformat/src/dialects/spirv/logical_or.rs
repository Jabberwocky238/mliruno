#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.LogicalOr`: Result is true if either Operand 1 or Operand 2 is true. Result is false     if both Operand 1 and Operand 2 are false.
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
/// %2 = spirv.LogicalOr %0, %1 : i1
/// %2 = spirv.LogicalOr %0, %1 : vector<4xi1>
/// ```
#[mlir::op(
    "spirv.LogicalOr",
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
pub struct LogicalOrOp<'a> {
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
        accept logicalor_accept_0 {
            input: r#"func.func @convert_logical_or_true_false_scalar(%arg: i1) -> (i1, i1) {
  %true = spirv.Constant true
  %false = spirv.Constant false
  %0 = spirv.LogicalOr %true, %arg: i1
  %1 = spirv.LogicalOr %arg, %false: i1
  return %0, %1: i1, i1
}

func.func @convert_logical_or_true_false_vector(%arg: vector<3xi1>) -> (vector<3xi1>, vector<3xi1>) {
  %true = spirv.Constant dense<true> : vector<3xi1>
  %false = spirv.Constant dense<false> : vector<3xi1>
  %0 = spirv.LogicalOr %true, %arg: vector<3xi1>
  %1 = spirv.LogicalOr %arg, %false: vector<3xi1>
  return %0, %1: vector<3xi1>, vector<3xi1>
}
"#,
            custom: r#"module {
  func.func @convert_logical_or_true_false_scalar(%arg0: i1) -> (i1, i1) {
    %true = spirv.Constant true
    %false = spirv.Constant false
    %0 = spirv.LogicalOr %true, %arg0 : i1
    %1 = spirv.LogicalOr %arg0, %false : i1
    return %0, %1 : i1, i1
  }
  func.func @convert_logical_or_true_false_vector(%arg0: vector<3xi1>) -> (vector<3xi1>, vector<3xi1>) {
    %cst_vec_3xi1 = spirv.Constant dense<true> : vector<3xi1>
    %cst_vec_3xi1_0 = spirv.Constant dense<false> : vector<3xi1>
    %0 = spirv.LogicalOr %cst_vec_3xi1, %arg0 : vector<3xi1>
    %1 = spirv.LogicalOr %arg0, %cst_vec_3xi1_0 : vector<3xi1>
    return %0, %1 : vector<3xi1>, vector<3xi1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1) -> (i1, i1), sym_name = "convert_logical_or_true_false_scalar"}> ({
  ^bb0(%arg1: i1):
    %4 = "spirv.Constant"() <{value = true}> : () -> i1
    %5 = "spirv.Constant"() <{value = false}> : () -> i1
    %6 = "spirv.LogicalOr"(%4, %arg1) : (i1, i1) -> i1
    %7 = "spirv.LogicalOr"(%arg1, %5) : (i1, i1) -> i1
    "func.return"(%6, %7) : (i1, i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xi1>) -> (vector<3xi1>, vector<3xi1>), sym_name = "convert_logical_or_true_false_vector"}> ({
  ^bb0(%arg0: vector<3xi1>):
    %0 = "spirv.Constant"() <{value = dense<true> : vector<3xi1>}> : () -> vector<3xi1>
    %1 = "spirv.Constant"() <{value = dense<false> : vector<3xi1>}> : () -> vector<3xi1>
    %2 = "spirv.LogicalOr"(%0, %arg0) : (vector<3xi1>, vector<3xi1>) -> vector<3xi1>
    %3 = "spirv.LogicalOr"(%arg0, %1) : (vector<3xi1>, vector<3xi1>) -> vector<3xi1>
    "func.return"(%2, %3) : (vector<3xi1>, vector<3xi1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
