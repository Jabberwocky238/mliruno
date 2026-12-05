#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.CL.pown`: Compute x to the power y, where y is an integer.
///
/// Result is x raised to the power y, where y is an integer.
///
/// The operand x must be a scalar or vector whose component type is
/// floating-point.
///
/// The y operand must be a scalar or vector with integer component type.
/// The number of components in x and y must be the same.
///
/// Result Type must be the same type as the type of x. Results are computed
/// per component.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.CL.pown %0, %1 : f32, i32 -> f32
/// %2 = spirv.CL.pown %0, %1 : vector<3xf32>, vector<3xi32> -> vector<3xf32>
/// ```
#[mlir::op(
    "spirv.CL.pown",
    verifier,
    format = "attr-dict $x `,` $y `:` type($x) `,` type($y) `->` type($result)",
    results(result),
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
        "y" = Tp::Or(&[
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
    matches("all of {x, result} have same type" = Same(
        What::Type,
        &[
            "x",
            "result"
        ]
    ))
)]
pub struct CLPownOp<'a> {
    #[slot(result)]
    pub x: ValueId,
    #[slot(y_ty)]
    pub y: ValueId,
    pub y_ty: Type<'a>,
    pub result: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for CLPownOp<'a> {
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
        accept cl_pown_accept_0 {
            input: r#"func.func @pown(%arg0 : f32, %arg1 : i32) -> () {
  %0 = spirv.CL.pown %arg0, %arg1 : f32, i32 -> f32
  return
}
"#,
            custom: r#"module {
  func.func @pown(%arg0: f32, %arg1: i32) {
    %0 = spirv.CL.pown %arg0, %arg1 : f32, i32 -> f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, i32) -> (), sym_name = "pown"}> ({
  ^bb0(%arg0: f32, %arg1: i32):
    %0 = "spirv.CL.pown"(%arg0, %arg1) : (f32, i32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cl_pown_accept_1 {
            input: r#"func.func @pown_vec(%arg0 : vector<3xf32>, %arg1 : vector<3xi32>) -> () {
  %0 = spirv.CL.pown %arg0, %arg1 : vector<3xf32>, vector<3xi32> -> vector<3xf32>
  return
}
"#,
            custom: r#"module {
  func.func @pown_vec(%arg0: vector<3xf32>, %arg1: vector<3xi32>) {
    %0 = spirv.CL.pown %arg0, %arg1 : vector<3xf32>, vector<3xi32> -> vector<3xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<3xf32>, vector<3xi32>) -> (), sym_name = "pown_vec"}> ({
  ^bb0(%arg0: vector<3xf32>, %arg1: vector<3xi32>):
    %0 = "spirv.CL.pown"(%arg0, %arg1) : (vector<3xf32>, vector<3xi32>) -> vector<3xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify cl_pown_reject_verify_2 {
            input: r#"func.func @pown_wrong_type_scalar(%arg0 : f32, %arg1 : vector<2xi32>) -> () {
  %0 = spirv.CL.pown %arg0, %arg1 : f32, vector<2xi32> -> f32
  return
}
"#,
            error: r#"'spirv.CL.pown' op operands must both be scalars or vectors"#,
        }
        reject_verify cl_pown_reject_verify_3 {
            input: r#"func.func @pown_wrong_type_vec(%arg0 : vector<3xf32>, %arg1 : vector<2xi32>) -> () {
  %0 = spirv.CL.pown %arg0, %arg1 : vector<3xf32>, vector<2xi32> -> vector<3xf32>
  return
}
"#,
            error: r#"'spirv.CL.pown' op operands must have the same number of elements"#,
        }
    }
}
