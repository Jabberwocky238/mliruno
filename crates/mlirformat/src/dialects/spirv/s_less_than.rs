#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.SLessThan`: Signed-integer comparison if Operand 1 is less than Operand 2.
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
/// %4 = spirv.SLessThan %0, %1 : i32
/// %5 = spirv.SLessThan %2, %3 : vector<4xi32>
///
/// ```
#[mlir::op(
    "spirv.SLessThan",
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
pub struct SLessThanOp<'a> {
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
        accept slessthan_accept_0 {
            input: r#"func.func @slt_vector(%arg0: vector<4xi32>, %arg1: vector<4xi32>) -> vector<4xi1> {
  %0 = spirv.SLessThan %arg0, %arg1 : vector<4xi32>
  return %0 : vector<4xi1>
}
"#,
            custom: r#"module {
  func.func @slt_vector(%arg0: vector<4xi32>, %arg1: vector<4xi32>) -> vector<4xi1> {
    %0 = spirv.SLessThan %arg0, %arg1 : vector<4xi32>
    return %0 : vector<4xi1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xi32>, vector<4xi32>) -> vector<4xi1>, sym_name = "slt_vector"}> ({
  ^bb0(%arg0: vector<4xi32>, %arg1: vector<4xi32>):
    %0 = "spirv.SLessThan"(%arg0, %arg1) : (vector<4xi32>, vector<4xi32>) -> vector<4xi1>
    "func.return"(%0) : (vector<4xi1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept slessthan_accept_1 {
            input: r#"func.func @clamp_slessthan(%input: si32, %min: si32, %max: si32) -> si32 {
  %0 = spirv.SLessThan %min, %input : si32
  %mid = spirv.Select %0, %input, %min : i1, si32
  %1 = spirv.SLessThan %mid, %max : si32
  %2 = spirv.Select %1, %mid, %max : i1, si32

  spirv.ReturnValue %2 : si32
}
"#,
            custom: r#"module {
  func.func @clamp_slessthan(%arg0: si32, %arg1: si32, %arg2: si32) -> si32 {
    %0 = spirv.SLessThan %arg1, %arg0 : si32
    %1 = spirv.Select %0, %arg0, %arg1 : i1, si32
    %2 = spirv.SLessThan %1, %arg2 : si32
    %3 = spirv.Select %2, %1, %arg2 : i1, si32
    spirv.ReturnValue %3 : si32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (si32, si32, si32) -> si32, sym_name = "clamp_slessthan"}> ({
  ^bb0(%arg0: si32, %arg1: si32, %arg2: si32):
    %0 = "spirv.SLessThan"(%arg1, %arg0) : (si32, si32) -> i1
    %1 = "spirv.Select"(%0, %arg0, %arg1) : (i1, si32, si32) -> si32
    %2 = "spirv.SLessThan"(%1, %arg2) : (si32, si32) -> i1
    %3 = "spirv.Select"(%2, %1, %arg2) : (i1, si32, si32) -> si32
    "spirv.ReturnValue"(%3) : (si32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept slessthan_accept_2 {
            input: r#"func.func @clamp_slessthan(%input: si32, %min: si32, %max: si32) -> si32 {
  %0 = spirv.SLessThan %input, %min : si32
  %mid = spirv.Select %0, %min, %input : i1, si32
  %1 = spirv.SLessThan %max, %input : si32
  %2 = spirv.Select %1, %max, %mid : i1, si32

  spirv.ReturnValue %2 : si32
}
"#,
            custom: r#"module {
  func.func @clamp_slessthan(%arg0: si32, %arg1: si32, %arg2: si32) -> si32 {
    %0 = spirv.SLessThan %arg0, %arg1 : si32
    %1 = spirv.Select %0, %arg1, %arg0 : i1, si32
    %2 = spirv.SLessThan %arg2, %arg0 : si32
    %3 = spirv.Select %2, %arg2, %1 : i1, si32
    spirv.ReturnValue %3 : si32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (si32, si32, si32) -> si32, sym_name = "clamp_slessthan"}> ({
  ^bb0(%arg0: si32, %arg1: si32, %arg2: si32):
    %0 = "spirv.SLessThan"(%arg0, %arg1) : (si32, si32) -> i1
    %1 = "spirv.Select"(%0, %arg1, %arg0) : (i1, si32, si32) -> si32
    %2 = "spirv.SLessThan"(%arg2, %arg0) : (si32, si32) -> i1
    %3 = "spirv.Select"(%2, %arg2, %1) : (i1, si32, si32) -> si32
    "spirv.ReturnValue"(%3) : (si32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
