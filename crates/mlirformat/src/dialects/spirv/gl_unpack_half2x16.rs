#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.UnpackHalf2x16`: Unpack 32-bit integer into two-component vector of 32-bit floats
///
/// Result is the two-component floating-point vector with components obtained by
/// unpacking a 32-bit unsigned integer into a pair of 16-bit values, interpreting
/// those values as 16-bit floating-point numbers according to the OpenGL
/// Specification, and converting them to 32-bit floating-point values. Subnormal
/// numbers are either preserved or flushed to zero, consistently within an
/// implementation.
///
/// The first component of the vector is obtained from the 16 least-significant bits
/// of v; the second component is obtained from the 16 most-significant bits of v.
///
/// The RelaxedPrecision Decoration only affects the conversion step of the instruction.
///
/// The v operand must be a scalar with 32-bit integer type.
///
/// Result Type must be a vector of 2 components whose type is 32-bit floating point.
///
/// #### Example:
///
/// ```mlir
/// %1 = spirv.GL.UnpackHalf2x16 %0 : i32 -> vector<2xf32>
/// ```
#[mlir::op(
    "spirv.GL.UnpackHalf2x16",
    format = "attr-dict $operand `:` type($operand) `->` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(
        operands = [K::Integer],
        results = [K::Vector]
    ),
    types(
        "operand" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "result" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Float(FloatKind::F32)),
            Tp::NumElements(
                Cmp::Eq,
                2
            )
        ])
    )
)]
pub struct GLUnpackHalf2x16Op<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    #[dtype(is = i32)]
    pub operand_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept gl_unpackhalf2x16_accept_0 {
            input: r#"func.func @unpack_half_2x16(%arg0 : i32) -> () {
  %0 = spirv.GL.UnpackHalf2x16 %arg0 : i32 -> vector<2xf32>
  return
}
"#,
            custom: r#"module {
  func.func @unpack_half_2x16(%arg0: i32) {
    %0 = spirv.GL.UnpackHalf2x16 %arg0 : i32 -> vector<2xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "unpack_half_2x16"}> ({
  ^bb0(%arg0: i32):
    %0 = "spirv.GL.UnpackHalf2x16"(%arg0) : (i32) -> vector<2xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify gl_unpackhalf2x16_reject_verify_1 {
            input: r#"func.func @unpack_half_2x16_i16_input(%arg0 : i16) -> () {
  %0 = spirv.GL.UnpackHalf2x16 %arg0 : i16 -> vector<2xf32>
  return
}
"#,
            error: r#"'spirv.GL.UnpackHalf2x16' op operand #0 must be Int32, but got 'i16'"#,
        }
        reject_verify gl_unpackhalf2x16_reject_verify_2 {
            input: r#"func.func @unpack_half_2x16_wrong_vec_size(%arg0 : i32) -> () {
  %0 = spirv.GL.UnpackHalf2x16 %arg0 : i32 -> vector<3xf32>
  return
}
"#,
            error: r#"'spirv.GL.UnpackHalf2x16' op result #0 must be vector of Float32 values of length 2, but got 'vector<3xf32>'"#,
        }
    }
}
