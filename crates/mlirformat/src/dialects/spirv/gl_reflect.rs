#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.Reflect`: Calculate reflection direction vector
///
/// For the incident vector I and surface orientation N, the result is the reflection direction:
///
/// I - 2 * dot(N, I) * N
///
/// N must already be normalized in order to achieve the desired result.
///
/// The operands must all be a scalar or vector whose component type is floating-point.
///
/// Result Type and the type of all operands must be the same type.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.GL.Reflect %0, %1 : f32
/// %3 = spirv.GL.Reflect %0, %1 : vector<3xf32>
/// ```
#[mlir::op(
    "spirv.GL.Reflect",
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
pub struct GLReflectOp<'a> {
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
        accept gl_reflect_accept_0 {
            input: r#"func.func @reflect_scalar(%arg0 : f32, %arg1 : f32) {
  %2 = spirv.GL.Reflect %arg0, %arg1 : f32
  return
}

func.func @reflect_vector(%arg0 : vector<3xf32>, %arg1 : vector<3xf32>) {
  %2 = spirv.GL.Reflect %arg0, %arg1 : vector<3xf32>
  return
}
"#,
            custom: r#"module {
  func.func @reflect_scalar(%arg0: f32, %arg1: f32) {
    %0 = spirv.GL.Reflect %arg0, %arg1 : f32
    return
  }
  func.func @reflect_vector(%arg0: vector<3xf32>, %arg1: vector<3xf32>) {
    %0 = spirv.GL.Reflect %arg0, %arg1 : vector<3xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, f32) -> (), sym_name = "reflect_scalar"}> ({
  ^bb0(%arg2: f32, %arg3: f32):
    %1 = "spirv.GL.Reflect"(%arg2, %arg3) : (f32, f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xf32>, vector<3xf32>) -> (), sym_name = "reflect_vector"}> ({
  ^bb0(%arg0: vector<3xf32>, %arg1: vector<3xf32>):
    %0 = "spirv.GL.Reflect"(%arg0, %arg1) : (vector<3xf32>, vector<3xf32>) -> vector<3xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify gl_reflect_reject_verify_1 {
            input: r#"func.func @reflect_invalid_type(%arg0 : i32, %arg1 : i32) {
  %0 = spirv.GL.Reflect %arg0, %arg1 : i32
  return
}
"#,
            error: r#"'spirv.GL.Reflect' op operand #0 must be 16/32/64-bit float or fixed-length vector of 16/32/64-bit float values of length 2/3/4/8/16 of ranks 1, but got 'i32'"#,
        }
    }
}
