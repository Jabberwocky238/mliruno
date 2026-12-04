#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.PackSnorm4x8`: Pack four-component vector of normalized 32-bit floats into a 32-bit integer
///
/// First, converts each component of the normalized floating-point value v into
/// 8-bit integer values. These are then packed into the result.
///
/// The conversion for component c of v to fixed point is done as follows:
///
/// ```text
/// round(clamp(c, -1, +1) * 127.0)
/// ```
///
/// The RelaxedPrecision Decoration only affects the conversion step of the instruction.
///
/// The first component of the vector is written to the least significant bits of the
/// output; the last component is written to the most significant bits.
///
/// The v operand must be a vector of 4 components whose type is a 32-bit floating-point.
///
/// Result Type must be a 32-bit integer type.
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.GL.PackSnorm4x8 %1 : vector<4xf32> -> i32
/// ```
#[mlir::op(
    "spirv.GL.PackSnorm4x8",
    format = "attr-dict $operand `:` type($operand) `->` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(
        operands = [K::Vector],
        results = [K::Integer]
    ),
    types(
        "operand" = Tp::And(&[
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
        ]),
        "result" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        )
    )
)]
pub struct GLPackSnorm4x8Op<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept gl_packsnorm4x8_accept_0 {
            input: r#"func.func @pack_snorm_4x8(%arg0 : vector<4xf32>) -> () {
  %0 = spirv.GL.PackSnorm4x8 %arg0 : vector<4xf32> -> i32
  return
}
"#,
            custom: r#"module {
  func.func @pack_snorm_4x8(%arg0: vector<4xf32>) {
    %0 = spirv.GL.PackSnorm4x8 %arg0 : vector<4xf32> -> i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf32>) -> (), sym_name = "pack_snorm_4x8"}> ({
  ^bb0(%arg0: vector<4xf32>):
    %0 = "spirv.GL.PackSnorm4x8"(%arg0) : (vector<4xf32>) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify gl_packsnorm4x8_reject_verify_1 {
            input: r#"func.func @pack_snorm_4x8_i16_output(%arg0 : vector<4xf32>) -> () {
  %0 = spirv.GL.PackSnorm4x8 %arg0 : vector<4xf32> -> i16
  return
}
"#,
            error: r#"'spirv.GL.PackSnorm4x8' op result #0 must be Int32, but got 'i16'"#,
        }
        reject_verify gl_packsnorm4x8_reject_verify_2 {
            input: r#"func.func @pack_snorm_4x8_wrong_vec_size(%arg0 : vector<3xf32>) -> () {
  %0 = spirv.GL.PackSnorm4x8 %arg0 : vector<3xf32> -> i32
  return
}
"#,
            error: r#"'spirv.GL.PackSnorm4x8' op operand #0 must be vector of Float32 values of length 4, but got 'vector<3xf32>'"#,
        }
    }
}
