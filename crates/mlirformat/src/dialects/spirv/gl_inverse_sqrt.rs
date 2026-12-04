#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.InverseSqrt`: Reciprocal of sqrt(operand)
///
/// Result is the reciprocal of sqrt x. The resulting value is NaN if x < 0.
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
/// %2 = spirv.GL.InverseSqrt %0 : f32
/// %3 = spirv.GL.InverseSqrt %1 : vector<3xf16>
/// ```
#[mlir::op("spirv.GL.InverseSqrt", format = "$operand `:` type($operand) attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects())]
pub struct GLInverseSqrtOp<'a> {
    #[slot(result)]
    pub operand: ValueId,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept gl_inversesqrt_accept_0 {
            input: r#"func.func @inversesqrt(%arg0 : f32) -> () {
  %2 = spirv.GL.InverseSqrt %arg0 : f32
  return
}

func.func @inversesqrtvec(%arg0 : vector<3xf16>) -> () {
  %2 = spirv.GL.InverseSqrt %arg0 : vector<3xf16>
  return
}
"#,
            custom: r#"module {
  func.func @inversesqrt(%arg0: f32) {
    %0 = spirv.GL.InverseSqrt %arg0 : f32
    return
  }
  func.func @inversesqrtvec(%arg0: vector<3xf16>) {
    %0 = spirv.GL.InverseSqrt %arg0 : vector<3xf16>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "inversesqrt"}> ({
  ^bb0(%arg1: f32):
    %1 = "spirv.GL.InverseSqrt"(%arg1) : (f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xf16>) -> (), sym_name = "inversesqrtvec"}> ({
  ^bb0(%arg0: vector<3xf16>):
    %0 = "spirv.GL.InverseSqrt"(%arg0) : (vector<3xf16>) -> vector<3xf16>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
