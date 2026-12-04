#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.NMin`: Return minimum of two floating-point operands, NaN-aware
///
/// Result is y if y < x; otherwise result is x, where x and y are interpreted
/// as floating-point. NMin considers a NaN argument as missing, so if one
/// operand is a NaN the result is the other operand. If both operands are NaNs,
/// the result is a NaN.
///
/// The operands must all be a scalar or vector whose component type is
/// floating-point.
///
/// Result Type and the type of all operands must be the same type. Results are
/// computed per component.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.GL.NMin %0, %1 : f32
/// %3 = spirv.GL.NMin %0, %1 : vector<3xf16>
/// ```
#[mlir::op("spirv.GL.NMin", format = "$lhs `,` $rhs attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects())]
pub struct GLNMinOp<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept gl_nmin_accept_0 {
            input: r#"func.func @nmin(%arg0 : f32, %arg1 : f32) {
  %0 = spirv.GL.NMin %arg0, %arg1 : f32
  return
}

func.func @nminvec(%arg0 : vector<3xf16>, %arg1 : vector<3xf16>) {
  %0 = spirv.GL.NMin %arg0, %arg1 : vector<3xf16>
  return
}
"#,
            custom: r#"module {
  func.func @nmin(%arg0: f32, %arg1: f32) {
    %0 = spirv.GL.NMin %arg0, %arg1 : f32
    return
  }
  func.func @nminvec(%arg0: vector<3xf16>, %arg1: vector<3xf16>) {
    %0 = spirv.GL.NMin %arg0, %arg1 : vector<3xf16>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, f32) -> (), sym_name = "nmin"}> ({
  ^bb0(%arg2: f32, %arg3: f32):
    %1 = "spirv.GL.NMin"(%arg2, %arg3) : (f32, f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xf16>, vector<3xf16>) -> (), sym_name = "nminvec"}> ({
  ^bb0(%arg0: vector<3xf16>, %arg1: vector<3xf16>):
    %0 = "spirv.GL.NMin"(%arg0, %arg1) : (vector<3xf16>, vector<3xf16>) -> vector<3xf16>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
