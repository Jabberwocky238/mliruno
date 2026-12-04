#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.PackHalf2x16`: Pack two-component vector of 32-bit floats into a 32-bit integer
///
/// Result is the unsigned integer obtained by converting the components of a
/// two-component floating-point vector to the 16-bit OpTypeFloat, and then packing
/// these two 16-bit integers into a 32-bit unsigned integer. The first vector
/// component specifies the 16 least-significant bits of the result; the second
/// component specifies the 16 most-significant bits.
///
/// The RelaxedPrecision Decoration only affects the conversion step of the instruction.
///
/// The v operand must be a vector of 2 components whose type is a 32-bit floating-point.
///
/// Result Type must be a 32-bit integer type.
///
/// #### Example:
///
/// ```mlir
/// %1 = spirv.GL.PackHalf2x16 %0 : vector<2xf32> -> i32
/// ```
#[mlir::op(
    "spirv.GL.PackHalf2x16",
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
                2
            )
        ]),
        "result" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        )
    )
)]
pub struct GLPackHalf2x16Op<'a> {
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
        accept gl_packhalf2x16_accept_0 {
            input: r#"func.func @pack_half_2x16(%arg0 : vector<2xf32>) -> () {
  %0 = spirv.GL.PackHalf2x16 %arg0 : vector<2xf32> -> i32
  return
}
"#,
            custom: r#"module {
  func.func @pack_half_2x16(%arg0: vector<2xf32>) {
    %0 = spirv.GL.PackHalf2x16 %arg0 : vector<2xf32> -> i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<2xf32>) -> (), sym_name = "pack_half_2x16"}> ({
  ^bb0(%arg0: vector<2xf32>):
    %0 = "spirv.GL.PackHalf2x16"(%arg0) : (vector<2xf32>) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify gl_packhalf2x16_reject_verify_1 {
            input: r#"func.func @pack_half_2x16_i16_output(%arg0 : vector<2xf32>) -> () {
  %0 = spirv.GL.PackHalf2x16 %arg0 : vector<2xf32> -> i16
  return
}
"#,
            error: r#"'spirv.GL.PackHalf2x16' op result #0 must be Int32, but got 'i16'"#,
        }
        reject_verify gl_packhalf2x16_reject_verify_2 {
            input: r#"func.func @pack_half_2x16_wrong_vec_size(%arg0 : vector<3xf32>) -> () {
  %0 = spirv.GL.PackHalf2x16 %arg0 : vector<3xf32> -> i32
  return
}
"#,
            error: r#"'spirv.GL.PackHalf2x16' op operand #0 must be vector of Float32 values of length 2, but got 'vector<3xf32>'"#,
        }
    }
}
