#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.Fract`: Returns the `x - floor(x)` of the operand
///
/// Result is:
///
/// ```text
/// fract(x) = x - floor(x)
/// fract(±0) = +0
/// fract(±Inf) = NaN
/// ```
///
/// The operand x must be a scalar or vector whose component type is floating-point.
///
/// Result Type and the type of x must be the same type. Results are computed per component.
///
/// #### Example:
///
/// ```mlir
/// %result = spirv.GL.Sqrt %x : f32
/// %result = spirv.GL.Sqrt %x : vector<3xf16>
/// ```
#[mlir::op(
    "spirv.GL.Fract",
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
pub struct GLFractOp<'a> {
    #[slot(result)]
    pub operand: ValueId,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept gl_fract_accept_0 {
            input: r#"func.func @fract(%arg0 : f32) -> () {
  %0 = spirv.GL.Fract %arg0 : f32
  return
}

func.func @fractvec(%arg0 : vector<3xf16>) -> () {
  %0 = spirv.GL.Fract %arg0 : vector<3xf16>
  return
}
"#,
            custom: r#"module {
  func.func @fract(%arg0: f32) {
    %0 = spirv.GL.Fract %arg0 : f32
    return
  }
  func.func @fractvec(%arg0: vector<3xf16>) {
    %0 = spirv.GL.Fract %arg0 : vector<3xf16>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "fract"}> ({
  ^bb0(%arg1: f32):
    %1 = "spirv.GL.Fract"(%arg1) : (f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xf16>) -> (), sym_name = "fractvec"}> ({
  ^bb0(%arg0: vector<3xf16>):
    %0 = "spirv.GL.Fract"(%arg0) : (vector<3xf16>) -> vector<3xf16>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify gl_fract_reject_verify_1 {
            input: r#"func.func @fract_invalid_type(%arg0 : i32) {
  %0 = spirv.GL.Fract %arg0 : i32
  return
}
"#,
            error: r#"'spirv.GL.Fract' op operand #0 must be 16/32/64-bit float or fixed-length vector of 16/32/64-bit float values of length 2/3/4/8/16 of ranks 1, but got 'i32'"#,
        }
    }
}
