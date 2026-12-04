#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.IsNormal`: Result is true if x is an IEEE normal number, otherwise result is false
///
/// Result Type must be a scalar or vector of Boolean type.
///
/// x must be a scalar or vector of floating-point type.  It must have the
/// same number of components as Result Type.
///
/// Results are computed per component.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.IsNormal %0: f32
/// %3 = spirv.IsNormal %1: vector<4xf32>
/// ```
#[mlir::op(
    "spirv.IsNormal",
    format = "$operand `:` type($operand) attr-dict",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameOperandsAndResultShape,
        SameTypeOperands
    ),
    effects(),
    kinds(results = [K::BoolLike]),
    types(
        "operand" = Tp::Or(&[
            Tp::Float(FloatKind::F16),
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64),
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
                    Tp::Float(FloatKind::F16),
                    Tp::Float(FloatKind::F32),
                    Tp::Float(FloatKind::F64)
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
        "operand",
        "result",
        Xf::I1Shape
    ))
)]
pub struct IsNormalOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
    #[dtype(i1 = operand_ty)]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept isnormal_accept_0 {
            input: r#"func.func @isnormal_scalar(%arg0: f32) -> i1 {
  %0 = spirv.IsNormal %arg0 : f32
  return %0 : i1
}

func.func @isnormal_vector(%arg0: vector<2xf32>) -> vector<2xi1> {
  %0 = spirv.IsNormal %arg0 : vector<2xf32>
  return %0 : vector<2xi1>
}


func.func @logicalBinary(%arg0 : i1, %arg1 : i1, %arg2 : i1)
{
  %0 = spirv.LogicalAnd %arg0, %arg1 : i1
  %1 = spirv.LogicalAnd %0, %arg2 : i1
  return
}

func.func @logicalBinary2(%arg0 : vector<4xi1>, %arg1 : vector<4xi1>)
{
  %0 = spirv.LogicalAnd %arg0, %arg1 : vector<4xi1>
  return
}
"#,
            custom: r#"module {
  func.func @isnormal_scalar(%arg0: f32) -> i1 {
    %0 = spirv.IsNormal %arg0 : f32
    return %0 : i1
  }
  func.func @isnormal_vector(%arg0: vector<2xf32>) -> vector<2xi1> {
    %0 = spirv.IsNormal %arg0 : vector<2xf32>
    return %0 : vector<2xi1>
  }
  func.func @logicalBinary(%arg0: i1, %arg1: i1, %arg2: i1) {
    %0 = spirv.LogicalAnd %arg0, %arg1 : i1
    %1 = spirv.LogicalAnd %0, %arg2 : i1
    return
  }
  func.func @logicalBinary2(%arg0: vector<4xi1>, %arg1: vector<4xi1>) {
    %0 = spirv.LogicalAnd %arg0, %arg1 : vector<4xi1>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> i1, sym_name = "isnormal_scalar"}> ({
  ^bb0(%arg6: f32):
    %4 = "spirv.IsNormal"(%arg6) : (f32) -> i1
    "func.return"(%4) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xf32>) -> vector<2xi1>, sym_name = "isnormal_vector"}> ({
  ^bb0(%arg5: vector<2xf32>):
    %3 = "spirv.IsNormal"(%arg5) : (vector<2xf32>) -> vector<2xi1>
    "func.return"(%3) : (vector<2xi1>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i1, i1, i1) -> (), sym_name = "logicalBinary"}> ({
  ^bb0(%arg2: i1, %arg3: i1, %arg4: i1):
    %1 = "spirv.LogicalAnd"(%arg2, %arg3) : (i1, i1) -> i1
    %2 = "spirv.LogicalAnd"(%1, %arg4) : (i1, i1) -> i1
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xi1>, vector<4xi1>) -> (), sym_name = "logicalBinary2"}> ({
  ^bb0(%arg0: vector<4xi1>, %arg1: vector<4xi1>):
    %0 = "spirv.LogicalAnd"(%arg0, %arg1) : (vector<4xi1>, vector<4xi1>) -> vector<4xi1>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
