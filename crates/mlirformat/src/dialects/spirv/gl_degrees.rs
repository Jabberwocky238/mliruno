#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.Degrees`: Convert a quantity in radians to degrees
///
/// Result is the quantity in degrees for the quantity x given in radians, i.e.,
/// (180 / π) * x.
///
/// The operand x must be a scalar or vector whose component type is 16-bit or
/// 32-bit floating-point.
///
/// Result Type and the type of x must be the same type. Results are computed
/// per component.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.GL.Degrees %0 : f32
/// %3 = spirv.GL.Degrees %1 : vector<3xf16>
/// ```
#[mlir::op(
    "spirv.GL.Degrees",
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
                    Tp::Float(FloatKind::F32)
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
                    Tp::Float(FloatKind::F32)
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
pub struct GLDegreesOp<'a> {
    #[slot(result)]
    pub operand: ValueId,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept gl_degrees_accept_0 {
            input: r#"func.func @degrees(%arg0 : f32) -> () {
  %2 = spirv.GL.Degrees %arg0 : f32
  return
}

func.func @degreesvec(%arg0 : vector<3xf16>) -> () {
  %2 = spirv.GL.Degrees %arg0 : vector<3xf16>
  return
}
"#,
            custom: r#"module {
  func.func @degrees(%arg0: f32) {
    %0 = spirv.GL.Degrees %arg0 : f32
    return
  }
  func.func @degreesvec(%arg0: vector<3xf16>) {
    %0 = spirv.GL.Degrees %arg0 : vector<3xf16>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "degrees"}> ({
  ^bb0(%arg1: f32):
    %1 = "spirv.GL.Degrees"(%arg1) : (f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xf16>) -> (), sym_name = "degreesvec"}> ({
  ^bb0(%arg0: vector<3xf16>):
    %0 = "spirv.GL.Degrees"(%arg0) : (vector<3xf16>) -> vector<3xf16>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify gl_degrees_reject_verify_1 {
            input: r#"func.func @degrees(%arg0 : i32) -> () {
  %2 = spirv.GL.Degrees %arg0 : i32
  return
}
"#,
            error: r#"'spirv.GL.Degrees' op operand #0 must be 16/32-bit float or fixed-length vector of 16/32-bit float values of length 2/3/4/8/16 of ranks 1, but got 'i32'"#,
        }
    }
}
