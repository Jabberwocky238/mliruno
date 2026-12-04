#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.CL.copysign`: Computes the value with the magnitude of x and the sign of y.
///
/// Result Type, x and y must be floating-point or vector(2,3,4,8,16) of
/// floating-point values.
///
/// All of the operands, including the Result Type operand, must be of the
/// same type.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.CL.copysign %0, %1 : f32
/// %3 = spirv.CL.copysign %0, %1 : vector<3xf16>
/// ```
#[mlir::op(
    "spirv.CL.copysign",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameOperandsAndResultType
    ),
    effects(),
    types(
        "lhs" = Tp::Or(&[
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
        "rhs" = Tp::Or(&[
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
pub struct CLCopysignOp<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cl_copysign_accept_0 {
            input: r#"func.func @copysign(%arg0 : f32, %arg1 : f32) -> () {
  %2 = spirv.CL.copysign %arg0, %arg1 : f32
  return
}
"#,
            custom: r#"module {
  func.func @copysign(%arg0: f32, %arg1: f32) {
    %0 = spirv.CL.copysign %arg0, %arg1 : f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, f32) -> (), sym_name = "copysign"}> ({
  ^bb0(%arg0: f32, %arg1: f32):
    %0 = "spirv.CL.copysign"(%arg0, %arg1) : (f32, f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cl_copysign_accept_1 {
            input: r#"func.func @copysign(%arg0 : vector<4xf16>, %arg1 : vector<4xf16>) -> () {
  %2 = spirv.CL.copysign %arg0, %arg1 : vector<4xf16>
  return
}
"#,
            custom: r#"module {
  func.func @copysign(%arg0: vector<4xf16>, %arg1: vector<4xf16>) {
    %0 = spirv.CL.copysign %arg0, %arg1 : vector<4xf16>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf16>, vector<4xf16>) -> (), sym_name = "copysign"}> ({
  ^bb0(%arg0: vector<4xf16>, %arg1: vector<4xf16>):
    %0 = "spirv.CL.copysign"(%arg0, %arg1) : (vector<4xf16>, vector<4xf16>) -> vector<4xf16>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
