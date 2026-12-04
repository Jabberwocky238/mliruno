#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.SSign`: Returns the sign of the operand
///
/// Result is 1 if x > 0, 0 if x = 0, or -1 if x < 0, where x is interpreted as
/// a signed integer.
///
/// Result Type and the type of x must both be integer scalar or integer vector
/// types. Result Type and operand types must have the same number of components
/// with the same component width. Results are computed per component.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.GL.SSign %0 : i32
/// %3 = spirv.GL.SSign %1 : vector<3xi16>
/// ```
#[mlir::op("spirv.GL.SSign", format = "$operand `:` type($operand) attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects())]
pub struct GLSSignOp<'a> {
    #[slot(result)]
    pub operand: ValueId,
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept gl_ssign_written {
            input: r#"func.func @f(%a0: i32) {
  %r = "spirv.GL.SSign"(%a0) : (i32) -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i32) {
    %0 = spirv.GL.SSign %arg0 : i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32):
    %0 = "spirv.GL.SSign"(%arg0) : (i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
