#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.Normalize`: Normalizes a vector operand
///
/// Result is the vector in the same direction as x but with a length of 1.
///
/// The operand x must be a scalar or vector whose component type is floating-point.
///
/// Result Type and the type of x must be the same type.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.GL.Normalize %0 : vector<3xf32>
/// %3 = spirv.GL.Normalize %1 : vector<4xf16>
/// ```
#[mlir::op(
    "spirv.GL.Normalize",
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
pub struct GLNormalizeOp<'a> {
    #[slot(result)]
    pub operand: ValueId,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept gl_normalize_accept_0 {
            input: r#"func.func @normalize_scalar(%arg0 : f32) {
  %2 = spirv.GL.Normalize %arg0 : f32
  return
}

func.func @normalize_vector(%arg0 : vector<3xf32>) {
  %2 = spirv.GL.Normalize %arg0 : vector<3xf32>
  return
}
"#,
            custom: r#"module {
  func.func @normalize_scalar(%arg0: f32) {
    %0 = spirv.GL.Normalize %arg0 : f32
    return
  }
  func.func @normalize_vector(%arg0: vector<3xf32>) {
    %0 = spirv.GL.Normalize %arg0 : vector<3xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "normalize_scalar"}> ({
  ^bb0(%arg1: f32):
    %1 = "spirv.GL.Normalize"(%arg1) : (f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xf32>) -> (), sym_name = "normalize_vector"}> ({
  ^bb0(%arg0: vector<3xf32>):
    %0 = "spirv.GL.Normalize"(%arg0) : (vector<3xf32>) -> vector<3xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify gl_normalize_reject_verify_1 {
            input: r#"func.func @normalize_invalid_type(%arg0 : i32) {
  %0 = spirv.GL.Normalize %arg0 : i32
  return
}
"#,
            error: r#"'spirv.GL.Normalize' op operand #0 must be 16/32/64-bit float or fixed-length vector of 16/32/64-bit float values of length 2/3/4/8/16 of ranks 1, but got 'i32'"#,
        }
    }
}
