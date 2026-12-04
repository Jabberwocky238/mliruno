#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.Distance`: Return distance between two points
///
/// Result is the distance between p0 and p1, i.e., length(p0 - p1).
///
/// The operands must all be a scalar or vector whose component type is floating-point.
///
/// Result Type must be a scalar of the same type as the component type of the operands.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.GL.Distance %0, %1 : vector<3xf32>, vector<3xf32> -> f32
/// ```
#[mlir::op(
    "spirv.GL.Distance",
    format = "$p0 `,` $p1 attr-dict `:` type($p0) `,` type($p1) `->` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types(
        "p0" = Tp::Or(&[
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
        "p1" = Tp::Or(&[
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
            Tp::Float(FloatKind::F64)
        ])
    ),
    matches(
        "all of {p0, p1} have same type" = Same(
            What::Type,
            &[
                "p0",
                "p1"
            ]
        ),
        "result type must match operand element type" = With(
            "p0",
            "result",
            Xf::ElemOrSelf
        )
    )
)]
pub struct GLDistanceOp<'a> {
    #[slot(p0_ty)]
    pub p0: ValueId,
    #[slot(p0_ty)]
    pub p1: ValueId,
    pub p0_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept gl_distance_accept_0 {
            input: r#"func.func @distance_scalar(%arg0 : f32, %arg1 : f32) {
  %0 = spirv.GL.Distance %arg0, %arg1 : f32, f32 -> f32
  return
}

func.func @distance_vector(%arg0 : vector<3xf32>, %arg1 : vector<3xf32>) {
  %0 = spirv.GL.Distance %arg0, %arg1 : vector<3xf32>, vector<3xf32> -> f32
  return
}
"#,
            custom: r#"module {
  func.func @distance_scalar(%arg0: f32, %arg1: f32) {
    %0 = spirv.GL.Distance %arg0, %arg1 : f32, f32 -> f32
    return
  }
  func.func @distance_vector(%arg0: vector<3xf32>, %arg1: vector<3xf32>) {
    %0 = spirv.GL.Distance %arg0, %arg1 : vector<3xf32>, vector<3xf32> -> f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, f32) -> (), sym_name = "distance_scalar"}> ({
  ^bb0(%arg2: f32, %arg3: f32):
    %1 = "spirv.GL.Distance"(%arg2, %arg3) : (f32, f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xf32>, vector<3xf32>) -> (), sym_name = "distance_vector"}> ({
  ^bb0(%arg0: vector<3xf32>, %arg1: vector<3xf32>):
    %0 = "spirv.GL.Distance"(%arg0, %arg1) : (vector<3xf32>, vector<3xf32>) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify gl_distance_reject_verify_1 {
            input: r#"func.func @distance_invalid_type(%arg0 : i32, %arg1 : i32) {
  %0 = spirv.GL.Distance %arg0, %arg1 : i32, i32 -> f32
  return
}
"#,
            error: r#"'spirv.GL.Distance' op operand #0 must be 16/32/64-bit float or fixed-length vector of 16/32/64-bit float values of length 2/3/4/8/16 of ranks 1, but got 'i32'"#,
        }
        reject_verify gl_distance_reject_verify_2 {
            input: r#"func.func @distance_invalid_result(%arg0 : f32, %arg1 : f32) {
  %0 = spirv.GL.Distance %arg0, %arg1 : f32, f32 -> i32
  return
}
"#,
            error: r#"'spirv.GL.Distance' op result #0 must be 16/32/64-bit float, but got 'i32'"#,
        }
    }
}
