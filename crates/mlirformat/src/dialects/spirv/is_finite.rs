#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.IsFinite`: Result is true if x is an IEEE Finite, otherwise result is false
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
/// %2 = spirv.IsFinite %0: f32
/// %3 = spirv.IsFinite %1: vector<4xf32>
/// ```
#[mlir::op(
    "spirv.IsFinite",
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
pub struct IsFiniteOp<'a> {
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
        accept isfinite_accept_0 {
            input: r#"func.func @isfinite_scalar(%arg0: f32) -> i1 {
  %0 = spirv.IsFinite %arg0 : f32
  return %0 : i1
}

func.func @isfinite_vector(%arg0: vector<2xf32>) -> vector<2xi1> {
  %0 = spirv.IsFinite %arg0 : vector<2xf32>
  return %0 : vector<2xi1>
}
"#,
            custom: r#"module {
  func.func @isfinite_scalar(%arg0: f32) -> i1 {
    %0 = spirv.IsFinite %arg0 : f32
    return %0 : i1
  }
  func.func @isfinite_vector(%arg0: vector<2xf32>) -> vector<2xi1> {
    %0 = spirv.IsFinite %arg0 : vector<2xf32>
    return %0 : vector<2xi1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> i1, sym_name = "isfinite_scalar"}> ({
  ^bb0(%arg1: f32):
    %1 = "spirv.IsFinite"(%arg1) : (f32) -> i1
    "func.return"(%1) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xf32>) -> vector<2xi1>, sym_name = "isfinite_vector"}> ({
  ^bb0(%arg0: vector<2xf32>):
    %0 = "spirv.IsFinite"(%arg0) : (vector<2xf32>) -> vector<2xi1>
    "func.return"(%0) : (vector<2xi1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
