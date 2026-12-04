#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.FOrdLessThanEqual`: Floating-point comparison if operands are ordered and Operand 1 is less     than or equal to Operand 2.
///
/// Result Type must be a scalar or vector of Boolean type.
///
/// The type of Operand 1 and Operand 2  must be a scalar or vector of
/// floating-point type.  They must have the same type, and they must have
/// the same number of components as Result Type.
///
/// Results are computed per component.
///
/// #### Example:
///
/// ```mlir
/// %4 = spirv.FOrdLessThanEqual %0, %1 : f32
/// %5 = spirv.FOrdLessThanEqual %2, %3 : vector<4xf32>
/// ```
#[mlir::op(
    "spirv.FOrdLessThanEqual",
    format = "$operand1 `,` $operand2 `:` type($operand1) attr-dict",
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
        "operand1" = Tp::Or(&[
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
        "operand2" = Tp::Or(&[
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
        "operand1",
        "result",
        Xf::I1Shape
    ))
)]
pub struct FOrdLessThanEqualOp<'a> {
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
        accept fordlessthanequal_accept_0 {
            input: r#"func.func @clamp_fordlessthanequal(%input: f32, %min: f32, %max: f32) -> f32 {
  %0 = spirv.FOrdLessThanEqual %min, %input : f32
  %mid = spirv.Select %0, %input, %min : i1, f32
  %1 = spirv.FOrdLessThanEqual %mid, %max : f32
  %2 = spirv.Select %1, %mid, %max : i1, f32

  spirv.ReturnValue %2 : f32
}
"#,
            custom: r#"module {
  func.func @clamp_fordlessthanequal(%arg0: f32, %arg1: f32, %arg2: f32) -> f32 {
    %0 = spirv.FOrdLessThanEqual %arg1, %arg0 : f32
    %1 = spirv.Select %0, %arg0, %arg1 : i1, f32
    %2 = spirv.FOrdLessThanEqual %1, %arg2 : f32
    %3 = spirv.Select %2, %1, %arg2 : i1, f32
    spirv.ReturnValue %3 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, f32, f32) -> f32, sym_name = "clamp_fordlessthanequal"}> ({
  ^bb0(%arg0: f32, %arg1: f32, %arg2: f32):
    %0 = "spirv.FOrdLessThanEqual"(%arg1, %arg0) : (f32, f32) -> i1
    %1 = "spirv.Select"(%0, %arg0, %arg1) : (i1, f32, f32) -> f32
    %2 = "spirv.FOrdLessThanEqual"(%1, %arg2) : (f32, f32) -> i1
    %3 = "spirv.Select"(%2, %1, %arg2) : (i1, f32, f32) -> f32
    "spirv.ReturnValue"(%3) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept fordlessthanequal_accept_1 {
            input: r#"func.func @clamp_fordlessthanequal(%input: f32, %min: f32, %max: f32) -> f32 {
  %0 = spirv.FOrdLessThanEqual %input, %min : f32
  %mid = spirv.Select %0, %min, %input : i1, f32
  %1 = spirv.FOrdLessThanEqual %max, %input : f32
  %2 = spirv.Select %1, %max, %mid : i1, f32

  spirv.ReturnValue %2 : f32
}
"#,
            custom: r#"module {
  func.func @clamp_fordlessthanequal(%arg0: f32, %arg1: f32, %arg2: f32) -> f32 {
    %0 = spirv.FOrdLessThanEqual %arg0, %arg1 : f32
    %1 = spirv.Select %0, %arg1, %arg0 : i1, f32
    %2 = spirv.FOrdLessThanEqual %arg2, %arg0 : f32
    %3 = spirv.Select %2, %arg2, %1 : i1, f32
    spirv.ReturnValue %3 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, f32, f32) -> f32, sym_name = "clamp_fordlessthanequal"}> ({
  ^bb0(%arg0: f32, %arg1: f32, %arg2: f32):
    %0 = "spirv.FOrdLessThanEqual"(%arg0, %arg1) : (f32, f32) -> i1
    %1 = "spirv.Select"(%0, %arg1, %arg0) : (i1, f32, f32) -> f32
    %2 = "spirv.FOrdLessThanEqual"(%arg2, %arg0) : (f32, f32) -> i1
    %3 = "spirv.Select"(%2, %arg2, %1) : (i1, f32, f32) -> f32
    "spirv.ReturnValue"(%3) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
