#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.Exp`: Exponentiation of Operand 1
///
/// Result is the natural exponentiation of x; e^x.
///
/// The operand x must be a scalar or vector whose component type is
/// 16-bit or 32-bit floating-point.
///
/// Result Type and the type of x must be the same type. Results are
/// computed per component.";
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.GL.Exp %0 : f32
/// %3 = spirv.GL.Exp %1 : vector<3xf16>
/// ```
#[mlir::op("spirv.GL.Exp", format = "$operand `:` type($operand) attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects())]
pub struct GLExpOp<'a> {
    #[slot(result)]
    pub operand: ValueId,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept gl_exp_accept_0 {
            input: r#"func.func @exp(%arg0 : f32) -> () {
  %2 = spirv.GL.Exp %arg0 : f32
  return
}

func.func @expvec(%arg0 : vector<3xf16>) -> () {
  %2 = spirv.GL.Exp %arg0 : vector<3xf16>
  return
}
"#,
            custom: r#"module {
  func.func @exp(%arg0: f32) {
    %0 = spirv.GL.Exp %arg0 : f32
    return
  }
  func.func @expvec(%arg0: vector<3xf16>) {
    %0 = spirv.GL.Exp %arg0 : vector<3xf16>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "exp"}> ({
  ^bb0(%arg1: f32):
    %1 = "spirv.GL.Exp"(%arg1) : (f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xf16>) -> (), sym_name = "expvec"}> ({
  ^bb0(%arg0: vector<3xf16>):
    %0 = "spirv.GL.Exp"(%arg0) : (vector<3xf16>) -> vector<3xf16>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify gl_exp_reject_verify_1 {
            input: r#"func.func @exp(%arg0 : i32) -> () {
  %2 = spirv.GL.Exp %arg0 : i32
  return
}
"#,
            error: r#"'spirv.GL.Exp' op operand #0 must be 16/32-bit float or fixed-length vector of 16/32-bit float values of length 2/3/4/8/16 of ranks 1, but got 'i32'"#,
        }
        reject_verify gl_exp_reject_verify_2 {
            input: r#"func.func @exp_bf16(%arg0 : bf16) -> () {
  %2 = spirv.GL.Exp %arg0 : bf16
  return
}
"#,
            error: r#"'spirv.GL.Exp' op operand #0 must be 16/32-bit float or fixed-length vector of 16/32-bit float values of length 2/3/4/8/16 of ranks 1, but got 'bf16'"#,
        }
    }
}
