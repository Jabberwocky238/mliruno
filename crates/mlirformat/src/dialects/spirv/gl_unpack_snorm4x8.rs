#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.UnpackSnorm4x8`: Unpack 32-bit integer into four-component vector of normalized 32-bit floats
///
/// First, unpacks a single 32-bit unsigned integer p into four 8-bit signed integers.
/// Then, each component is converted to a normalized floating-point value to generate
/// the result. The conversion for unpacked fixed-point value f to floating point is
/// done as follows:
///
/// ```text
/// clamp(f / 127.0, -1, +1)
/// ```
///
/// The first component of the result is extracted from the least significant bits of the
/// input; the last component is extracted from the most significant bits.
///
/// The RelaxedPrecision Decoration only affects the conversion step of the instruction.
///
/// The p operand must be a scalar with 32-bit integer type.
///
/// Result Type must be a vector of 4 components whose type is 32-bit floating point.
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.GL.UnpackSnorm4x8 %1 : i32 -> vector<4xf32>
/// ```
#[mlir::op(
    "spirv.GL.UnpackSnorm4x8",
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
                4
            )
        ])
    )
)]
pub struct GLUnpackSnorm4x8Op<'a> {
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
        accept gl_unpacksnorm4x8_accept_0 {
            input: r#"func.func @unpack_snorm_4x8(%arg0 : i32) -> () {
  %0 = spirv.GL.UnpackSnorm4x8 %arg0 : i32 -> vector<4xf32>
  return
}
"#,
            custom: r#"module {
  func.func @unpack_snorm_4x8(%arg0: i32) {
    %0 = spirv.GL.UnpackSnorm4x8 %arg0 : i32 -> vector<4xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "unpack_snorm_4x8"}> ({
  ^bb0(%arg0: i32):
    %0 = "spirv.GL.UnpackSnorm4x8"(%arg0) : (i32) -> vector<4xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify gl_unpacksnorm4x8_reject_verify_1 {
            input: r#"func.func @unpack_snorm_4x8_i16_input(%arg0 : i16) -> () {
  %0 = spirv.GL.UnpackSnorm4x8 %arg0 : i16 -> vector<4xf32>
  return
}
"#,
            error: r#"'spirv.GL.UnpackSnorm4x8' op operand #0 must be Int32, but got 'i16'"#,
        }
        reject_verify gl_unpacksnorm4x8_reject_verify_2 {
            input: r#"func.func @unpack_snorm_4x8_wrong_vec_size(%arg0 : i32) -> () {
  %0 = spirv.GL.UnpackSnorm4x8 %arg0 : i32 -> vector<3xf32>
  return
}
"#,
            error: r#"'spirv.GL.UnpackSnorm4x8' op result #0 must be vector of Float32 values of length 4, but got 'vector<3xf32>'"#,
        }
    }
}
