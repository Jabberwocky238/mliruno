#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.Log2`: Result is the base-2 logarithm of x
///
/// Result is the base-2 logarithm of x, i.e., the value y which satisfies the
/// equation x = 2**y. The resulting value is NaN if x < 0. Moreover:
///
/// ```text
/// log(Inf) = Inf
/// log(1.0) = +0
/// log(±0) = -Inf
/// ```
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
/// %2 = spirv.GL.Log2 %0 : f32
/// %3 = spirv.GL.Log2 %1 : vector<3xf16>
/// ```
#[mlir::op(
    "spirv.GL.Log2",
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
pub struct GLLog2Op<'a> {
    #[slot(result)]
    pub operand: ValueId,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept gl_log2_accept_0 {
            input: r#"func.func @log2(%arg0 : f32) -> () {
  %0 = spirv.GL.Log2 %arg0 : f32
  return
}

func.func @log2vec(%arg0 : vector<3xf16>) -> () {
  %0 = spirv.GL.Log2 %arg0 : vector<3xf16>
  return
}
"#,
            custom: r#"module {
  func.func @log2(%arg0: f32) {
    %0 = spirv.GL.Log2 %arg0 : f32
    return
  }
  func.func @log2vec(%arg0: vector<3xf16>) {
    %0 = spirv.GL.Log2 %arg0 : vector<3xf16>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "log2"}> ({
  ^bb0(%arg1: f32):
    %1 = "spirv.GL.Log2"(%arg1) : (f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xf16>) -> (), sym_name = "log2vec"}> ({
  ^bb0(%arg0: vector<3xf16>):
    %0 = "spirv.GL.Log2"(%arg0) : (vector<3xf16>) -> vector<3xf16>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify gl_log2_reject_verify_1 {
            input: r#"func.func @log2_invalid_type(%arg0 : i32) -> () {
  %0 = spirv.GL.Log2 %arg0 : i32
  return
}
"#,
            error: r#"'spirv.GL.Log2' op operand #0 must be 16/32-bit float or fixed-length vector of 16/32-bit float values of length 2/3/4/8/16 of ranks 1, but got 'i32'"#,
        }
    }
}
