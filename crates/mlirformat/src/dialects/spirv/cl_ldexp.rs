#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.CL.ldexp`: Builds y such that y = significand * 2^exponent.
///
/// Builds a floating-point number from x and the corresponding
/// integral exponent of two in exp:
///
/// significand * 2^exponent
///
/// The operand x must be a scalar or vector whose component type is
/// floating-point.
///
/// The exp operand must be a scalar or vector with integer component type.
/// The number of components in x and exp must be the same.
///
/// Result Type must be the same type as the type of x. Results are computed
/// per component.
///
/// #### Example:
///
/// ```mlir
/// %y = spirv.CL.ldexp %x, %exp : f32, i32 -> f32
/// %y = spirv.CL.ldexp %x, %exp : vector<3xf32>, vector<3xi32> -> vector<3xf32>
/// ```
#[mlir::op(
    "spirv.CL.ldexp",
    verifier,
    format = "attr-dict $x `,` $exp `:` type($x) `,` type($exp) `->` type($y)",
    results(y),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types(
        "x" = Tp::Or(&[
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
        "exp" = Tp::Or(&[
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
        "y" = Tp::Or(&[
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
    ),
    matches("all of {x, y} have same type" = Same(
        What::Type,
        &[
            "x",
            "y"
        ]
    ))
)]
pub struct CLLdexpOp<'a> {
    #[slot(y)]
    pub x: ValueId,
    #[slot(exp_ty)]
    pub exp: ValueId,
    pub exp_ty: Type<'a>,
    pub y: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for CLLdexpOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            super::Rules::float_int(ssa, op)?;
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cl_ldexp_accept_0 {
            input: r#"func.func @ldexp(%arg0 : f32, %arg1 : i32) -> () {
  %0 = spirv.CL.ldexp %arg0, %arg1 : f32, i32 -> f32
  return
}
"#,
            custom: r#"module {
  func.func @ldexp(%arg0: f32, %arg1: i32) {
    %0 = spirv.CL.ldexp %arg0, %arg1 : f32, i32 -> f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, i32) -> (), sym_name = "ldexp"}> ({
  ^bb0(%arg0: f32, %arg1: i32):
    %0 = "spirv.CL.ldexp"(%arg0, %arg1) : (f32, i32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cl_ldexp_accept_1 {
            input: r#"func.func @ldexp_vec(%arg0 : vector<3xf32>, %arg1 : vector<3xi32>) -> () {
  %0 = spirv.CL.ldexp %arg0, %arg1 : vector<3xf32>, vector<3xi32> -> vector<3xf32>
  return
}
"#,
            custom: r#"module {
  func.func @ldexp_vec(%arg0: vector<3xf32>, %arg1: vector<3xi32>) {
    %0 = spirv.CL.ldexp %arg0, %arg1 : vector<3xf32>, vector<3xi32> -> vector<3xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<3xf32>, vector<3xi32>) -> (), sym_name = "ldexp_vec"}> ({
  ^bb0(%arg0: vector<3xf32>, %arg1: vector<3xi32>):
    %0 = "spirv.CL.ldexp"(%arg0, %arg1) : (vector<3xf32>, vector<3xi32>) -> vector<3xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify cl_ldexp_reject_verify_2 {
            input: r#"func.func @ldexp_wrong_type_scalar(%arg0 : f32, %arg1 : vector<2xi32>) -> () {
  %0 = spirv.CL.ldexp %arg0, %arg1 : f32, vector<2xi32> -> f32
  return
}
"#,
            error: r#"'spirv.CL.ldexp' op operands must both be scalars or vectors"#,
        }
        reject_verify cl_ldexp_reject_verify_3 {
            input: r#"func.func @ldexp_wrong_type_vec_1(%arg0 : vector<3xf32>, %arg1 : i32) -> () {
  %0 = spirv.CL.ldexp %arg0, %arg1 : vector<3xf32>, i32 -> vector<3xf32>
  return
}
"#,
            error: r#"'spirv.CL.ldexp' op operands must both be scalars or vectors"#,
        }
    }
}
