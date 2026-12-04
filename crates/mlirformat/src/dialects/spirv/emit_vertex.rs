#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.EmitVertex`: Emits the current values of all output variables to the current output     primitive. After execution, the values of all output variables are     undefined.
///
/// This instruction must only be used when only one stream is present.
///
/// #### Example:
///
/// ```mlir
/// spirv.EmitVertex
/// ```
#[mlir::op(
    "spirv.EmitVertex",
    format = "attr-dict"
)]
pub struct EmitVertexOp<'a> {
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept emitvertex_accept_0 {
            input: r#"func.func @emit_vertex() {
  spirv.EmitVertex
  spirv.Return
}


func.func @end_primitive() {
  spirv.EndPrimitive
  spirv.Return
}
"#,
            custom: r#"module {
  func.func @emit_vertex() {
    spirv.EmitVertex
    spirv.Return
  }
  func.func @end_primitive() {
    spirv.EndPrimitive
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "emit_vertex"}> ({
    "spirv.EmitVertex"() : () -> ()
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "end_primitive"}> ({
    "spirv.EndPrimitive"() : () -> ()
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept emitvertex_accept_1 {
            input: r#"spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Geometry], []> {
  spirv.GlobalVariable @out : !spirv.ptr<!spirv.struct<(vector<4xf32>, f32, !spirv.array<1 x f32>)>, Output> 
  spirv.func @primitive_ops() "None" {
    spirv.EmitVertex
    spirv.EndPrimitive
    spirv.Return
  }
  spirv.EntryPoint "Geometry" @primitive_ops, @out
  spirv.ExecutionMode @primitive_ops "InputPoints"
  spirv.ExecutionMode @primitive_ops "Invocations", 1
  spirv.ExecutionMode @primitive_ops "OutputLineStrip"
  spirv.ExecutionMode @primitive_ops "OutputVertices", 2
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Geometry], []> {
    spirv.GlobalVariable @out : !spirv.ptr<!spirv.struct<(vector<4xf32>, f32, !spirv.array<1 x f32>)>, Output>
    spirv.func @primitive_ops() "None" {
      spirv.EmitVertex
      spirv.EndPrimitive
      spirv.Return
    }
    spirv.EntryPoint "Geometry" @primitive_ops, @out
    spirv.ExecutionMode @primitive_ops "InputPoints"
    spirv.ExecutionMode @primitive_ops "Invocations", 1
    spirv.ExecutionMode @primitive_ops "OutputLineStrip"
    spirv.ExecutionMode @primitive_ops "OutputVertices", 2
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.0, [Geometry], []>}> ({
    "spirv.GlobalVariable"() <{sym_name = "out", type = !spirv.ptr<!spirv.struct<(vector<4xf32>, f32, !spirv.array<1 x f32>)>, Output>}> : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "primitive_ops"}> ({
      "spirv.EmitVertex"() : () -> ()
      "spirv.EndPrimitive"() : () -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.EntryPoint"() <{execution_model = #spirv.execution_model<Geometry>, fn = @primitive_ops, interface = [@out]}> : () -> ()
    "spirv.ExecutionMode"() <{execution_mode = #spirv.execution_mode<InputPoints>, fn = @primitive_ops, values = []}> : () -> ()
    "spirv.ExecutionMode"() <{execution_mode = #spirv.execution_mode<Invocations>, fn = @primitive_ops, values = [1 : i32]}> : () -> ()
    "spirv.ExecutionMode"() <{execution_mode = #spirv.execution_mode<OutputLineStrip>, fn = @primitive_ops, values = []}> : () -> ()
    "spirv.ExecutionMode"() <{execution_mode = #spirv.execution_mode<OutputVertices>, fn = @primitive_ops, values = [2 : i32]}> : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
