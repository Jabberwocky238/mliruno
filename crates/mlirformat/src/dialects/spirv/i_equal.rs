#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.IEqual`: Integer comparison for equality.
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
/// %4 = spirv.IEqual %0, %1 : i32
/// %5 = spirv.IEqual %2, %3 : vector<4xi32>
/// ```
#[mlir::op(
    "spirv.IEqual",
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
pub struct IEqualOp<'a> {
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
        accept iequal_accept_0 {
            input: r#"func.func @iequal_scalar(%arg0: i32, %arg1: i32) -> i1 {
  %0 = spirv.IEqual %arg0, %arg1 : i32
  return %0 : i1
}
"#,
            custom: r#"module {
  func.func @iequal_scalar(%arg0: i32, %arg1: i32) -> i1 {
    %0 = spirv.IEqual %arg0, %arg1 : i32
    return %0 : i1
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> i1, sym_name = "iequal_scalar"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "spirv.IEqual"(%arg0, %arg1) : (i32, i32) -> i1
    "func.return"(%0) : (i1) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept iequal_accept_1 {
            input: r#"func.func @iequal_vector(%arg0: vector<4xi32>, %arg1: vector<4xi32>) -> vector<4xi1> {
  %0 = spirv.IEqual %arg0, %arg1 : vector<4xi32>
  return %0 : vector<4xi1>
}
"#,
            custom: r#"module {
  func.func @iequal_vector(%arg0: vector<4xi32>, %arg1: vector<4xi32>) -> vector<4xi1> {
    %0 = spirv.IEqual %arg0, %arg1 : vector<4xi32>
    return %0 : vector<4xi1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xi32>, vector<4xi32>) -> vector<4xi1>, sym_name = "iequal_vector"}> ({
  ^bb0(%arg0: vector<4xi32>, %arg1: vector<4xi32>):
    %0 = "spirv.IEqual"(%arg0, %arg1) : (vector<4xi32>, vector<4xi32>) -> vector<4xi1>
    "func.return"(%0) : (vector<4xi1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept iequal_accept_2 {
            input: r#"func.func @convert_logical_not_to_not_equal(%arg0: vector<3xi64>, %arg1: vector<3xi64>) -> vector<3xi1> {
  %2 = spirv.IEqual %arg0, %arg1 : vector<3xi64>
  %3 = spirv.LogicalNot %2 : vector<3xi1>
  spirv.ReturnValue %3 : vector<3xi1>
}
"#,
            custom: r#"module {
  func.func @convert_logical_not_to_not_equal(%arg0: vector<3xi64>, %arg1: vector<3xi64>) -> vector<3xi1> {
    %0 = spirv.IEqual %arg0, %arg1 : vector<3xi64>
    %1 = spirv.LogicalNot %0 : vector<3xi1>
    spirv.ReturnValue %1 : vector<3xi1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<3xi64>, vector<3xi64>) -> vector<3xi1>, sym_name = "convert_logical_not_to_not_equal"}> ({
  ^bb0(%arg0: vector<3xi64>, %arg1: vector<3xi64>):
    %0 = "spirv.IEqual"(%arg0, %arg1) : (vector<3xi64>, vector<3xi64>) -> vector<3xi1>
    %1 = "spirv.LogicalNot"(%0) : (vector<3xi1>) -> vector<3xi1>
    "spirv.ReturnValue"(%1) : (vector<3xi1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
