#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.Length`: Return the length of a vector x
///
/// Result is the length of vector x, i.e., sqrt(x[0]**2 + x[1]**2 + ...).
///
/// The operand x must be a scalar or vector whose component type is floating-point.
///
/// Result Type must be a scalar of the same type as the component type of x.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.GL.Length %0 : vector<3xf32> -> f32
/// %3 = spirv.GL.Length %1 : f32 -> f32
/// ```
#[mlir::op(
    "spirv.GL.Length",
    format = "$operand attr-dict `:` type($operand) `->` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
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
            Tp::Float(FloatKind::F64)
        ])
    ),
    matches("result type must match operand element type" = With(
        "operand",
        "result",
        Xf::ElemOrSelf
    ))
)]
pub struct GLLengthOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept gl_length_accept_0 {
            input: r#"func.func @length(%arg0 : f32) -> () {
  %0 = spirv.GL.Length %arg0 : f32 -> f32
  return
}

func.func @lengthvec(%arg0 : vector<3xf32>) -> () {
  %0 = spirv.GL.Length %arg0 : vector<3xf32> -> f32
  return
}
"#,
            custom: r#"module {
  func.func @length(%arg0: f32) {
    %0 = spirv.GL.Length %arg0 : f32 -> f32
    return
  }
  func.func @lengthvec(%arg0: vector<3xf32>) {
    %0 = spirv.GL.Length %arg0 : vector<3xf32> -> f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "length"}> ({
  ^bb0(%arg1: f32):
    %1 = "spirv.GL.Length"(%arg1) : (f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xf32>) -> (), sym_name = "lengthvec"}> ({
  ^bb0(%arg0: vector<3xf32>):
    %0 = "spirv.GL.Length"(%arg0) : (vector<3xf32>) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify gl_length_reject_verify_1 {
            input: r#"func.func @length_i32_in(%arg0 : i32) -> () {
  %0 = spirv.GL.Length %arg0 : i32 -> f32
  return
}
"#,
            error: r#"'spirv.GL.Length' op operand #0 must be 16/32/64-bit float or fixed-length vector of 16/32/64-bit float values of length 2/3/4/8/16 of ranks 1, but got 'i32'"#,
        }
        reject_verify gl_length_reject_verify_2 {
            input: r#"func.func @length_f16_in(%arg0 : f16) -> () {
  %0 = spirv.GL.Length %arg0 : f16 -> f32
  return
}
"#,
            error: r#"'spirv.GL.Length' op failed to verify that result type must match operand element type"#,
        }
    }
}
