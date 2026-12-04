#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.CL.acosh`: Compute the inverse hyperbolic cosine of x .
///
/// Result is an angle in radians.
///
/// Result Type and x must be floating-point or vector(2,3,4,8,16) of
/// floating-point values.
///
/// All of the operands, including the Result Type operand, must be of the
/// same type.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.CL.acosh %0 : f32
/// %3 = spirv.CL.acosh %1 : vector<4xf16>
/// ```
#[mlir::op(
    "spirv.CL.acosh",
    format = "$operand `:` type($operand) attr-dict",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameOperandsAndResultType
    ),
    effects(),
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
        ])
    )
)]
pub struct CLAcoshOp<'a> {
    #[slot(result)]
    pub operand: ValueId,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cl_acosh_accept_0 {
            input: r#"func.func @acosh(%arg0 : f32) -> () {
  %2 = spirv.CL.acosh %arg0 : f32
  return
}
"#,
            custom: r#"module {
  func.func @acosh(%arg0: f32) {
    %0 = spirv.CL.acosh %arg0 : f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "acosh"}> ({
  ^bb0(%arg0: f32):
    %0 = "spirv.CL.acosh"(%arg0) : (f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cl_acosh_accept_1 {
            input: r#"func.func @acosh(%arg0 : vector<4xf16>) -> () {
  %2 = spirv.CL.acosh %arg0 : vector<4xf16>
  return
}
"#,
            custom: r#"module {
  func.func @acosh(%arg0: vector<4xf16>) {
    %0 = spirv.CL.acosh %arg0 : vector<4xf16>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf16>) -> (), sym_name = "acosh"}> ({
  ^bb0(%arg0: vector<4xf16>):
    %0 = "spirv.CL.acosh"(%arg0) : (vector<4xf16>) -> vector<4xf16>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
