#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.FrexpStruct`: Splits x into two components such that x = significand * 2^exponent
///
/// Result is a structure containing x split into a floating-point significand
/// in the range (-1.0, 0.5] or [0.5, 1.0) and an integral exponent of 2, such that:
///
/// x = significand * 2^exponent
///
/// If x is a zero, the exponent is 0.0. If x is an infinity or a NaN, the
/// exponent is poison. If x is 0.0, the significand is 0.0. If x is -0.0,
/// the significand is -0.0
///
/// Result Type must be an OpTypeStruct with two members. Member 0 must have
/// the same type as the type of x. Member 0 holds the significand. Member 1
/// must be a scalar or vector with integer component type, with 32-bit
/// component width. Member 1 holds the exponent. These two members and x must
/// have the same number of components.
///
/// The operand x must be a scalar or vector whose component type is
/// floating-point.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.GL.FrexpStruct %0 : f32 -> !spirv.struct<f32, i32>
/// %3 = spirv.GL.FrexpStruct %0 : vector<3xf32> -> !spirv.struct<vector<3xf32>, vector<3xi32>>
/// ```
#[mlir::op(
    "spirv.GL.FrexpStruct",
    format = "attr-dict $operand `:` type($operand) `->` type($result)",
    results(result),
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
        "result" = Tp::Dialect("spirv.struct")
    )
)]
pub struct GLFrexpStructOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept gl_frexpstruct_accept_0 {
            input: r#"func.func @frexp_struct(%arg0 : f32) -> () {
  %2 = spirv.GL.FrexpStruct %arg0 : f32 -> !spirv.struct<(f32, i32)>
  return
}

func.func @frexp_struct_64(%arg0 : f64) -> () {
  %2 = spirv.GL.FrexpStruct %arg0 : f64 -> !spirv.struct<(f64, i32)>
  return
}

func.func @frexp_struct_vec(%arg0 : vector<3xf32>) -> () {
  %2 = spirv.GL.FrexpStruct %arg0 : vector<3xf32> -> !spirv.struct<(vector<3xf32>, vector<3xi32>)>
  return
}
"#,
            custom: r#"module {
  func.func @frexp_struct(%arg0: f32) {
    %0 = spirv.GL.FrexpStruct %arg0 : f32 -> !spirv.struct<(f32, i32)>
    return
  }
  func.func @frexp_struct_64(%arg0: f64) {
    %0 = spirv.GL.FrexpStruct %arg0 : f64 -> !spirv.struct<(f64, i32)>
    return
  }
  func.func @frexp_struct_vec(%arg0: vector<3xf32>) {
    %0 = spirv.GL.FrexpStruct %arg0 : vector<3xf32> -> !spirv.struct<(vector<3xf32>, vector<3xi32>)>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "frexp_struct"}> ({
  ^bb0(%arg2: f32):
    %2 = "spirv.GL.FrexpStruct"(%arg2) : (f32) -> !spirv.struct<(f32, i32)>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f64) -> (), sym_name = "frexp_struct_64"}> ({
  ^bb0(%arg1: f64):
    %1 = "spirv.GL.FrexpStruct"(%arg1) : (f64) -> !spirv.struct<(f64, i32)>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xf32>) -> (), sym_name = "frexp_struct_vec"}> ({
  ^bb0(%arg0: vector<3xf32>):
    %0 = "spirv.GL.FrexpStruct"(%arg0) : (vector<3xf32>) -> !spirv.struct<(vector<3xf32>, vector<3xi32>)>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify gl_frexpstruct_reject_verify_1 {
            input: r#"func.func @frexp_struct_wrong_type(%arg0 : i32) -> () {
  %2 = spirv.GL.FrexpStruct %arg0 : i32 -> !spirv.struct<(i32, i32)>
  return
}
"#,
            error: r#"'spirv.GL.FrexpStruct' op operand #0 must be 16/32/64-bit float or fixed-length vector of 16/32/64-bit float values of length 2/3/4/8/16 of ranks 1, but got 'i32'"#,
        }
    }
}
