#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.FSign`: Returns the sign of the operand
///
/// Result is 1.0 if x > 0, 0.0 if x = 0, or -1.0 if x < 0.
///
/// The operand x must be a scalar or vector whose component type is
/// floating-point.
///
/// Result Type and the type of x must be the same type. Results are computed
/// per component.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.GL.FSign %0 : f32
/// %3 = spirv.GL.FSign %1 : vector<3xf16>
/// ```
#[mlir::op("spirv.GL.FSign", format = "$operand `:` type($operand) attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects())]
pub struct GLFSignOp<'a> {
    #[slot(result)]
    pub operand: ValueId,
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept gl_fsign_written {
            input: r#"func.func @f(%a0: f32) {
  %r = "spirv.GL.FSign"(%a0) : (f32) -> f32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: f32) {
    %0 = spirv.GL.FSign %arg0 : f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: f32):
    %0 = "spirv.GL.FSign"(%arg0) : (f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
