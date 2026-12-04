#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.EXT.SetMeshOutputs`: Sets the actual output size of the primitives and vertices that the mesh     shader workgroup will emit upon completion.
///
/// Vertex Count must be a 32-bit unsigned integer value. It defines the array size
/// of per-vertex outputs.
///
/// Primitive Count must a 32-bit unsigned integer value. It defines the array size
/// of per-primitive outputs.
///
/// The arguments are taken from the first invocation in each workgroup. Behavior
/// is undefined if any invocation executes this instruction more than once or
/// under non-uniform control flow. Behavior is undefined if there is any control
/// flow path to an output write that is not preceded by this instruction.
///
/// This instruction is only valid in the MeshEXT Execution Model.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// spirv.SetMeshOutputsEXT %vcount, %pcount : i32, i32
/// ```
#[mlir::op(
    "spirv.EXT.SetMeshOutputs",
    format = "$vertex_count `,` $primitive_count attr-dict `:` qualified(type($vertex_count)) `,` qualified(type($primitive_count))",
    types(
        "vertex_count" = Tp::Or(&[
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(32),
                Some(Sign::Unsigned)
            )
        ]),
        "primitive_count" = Tp::Or(&[
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(32),
                Some(Sign::Unsigned)
            )
        ])
    )
)]
pub struct EXTSetMeshOutputsOp<'a> {
    #[slot(vertex_count_ty)]
    pub vertex_count: ValueId,
    #[slot(primitive_count_ty)]
    pub primitive_count: ValueId,
    pub vertex_count_ty: Type<'a>,
    pub primitive_count_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept ext_setmeshoutputs_accept_0 {
            input: r#"func.func @set_mesh_outputs(%0 : i32, %1 : i32) {
  spirv.EXT.SetMeshOutputs %0, %1 : i32, i32
  spirv.Return
}
"#,
            custom: r#"module {
  func.func @set_mesh_outputs(%arg0: i32, %arg1: i32) {
    spirv.EXT.SetMeshOutputs %arg0, %arg1 : i32, i32
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "set_mesh_outputs"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    "spirv.EXT.SetMeshOutputs"(%arg0, %arg1) : (i32, i32) -> ()
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept ext_setmeshoutputs_accept_1 {
            input: r#"spirv.module Logical GLSL450 requires #spirv.vce<v1.4, [MeshShadingEXT], [SPV_EXT_mesh_shader]> {
  spirv.func @emit_mesh_tasks() "None" {
    %0 = spirv.Constant 1 : i32
    spirv.EXT.EmitMeshTasks %0, %0, %0 : i32, i32, i32
  }
  spirv.func @set_mesh_outputs(%0 : i32, %1 : i32) "None" {
    spirv.EXT.SetMeshOutputs %0, %1 : i32, i32
    spirv.Return
  }
  spirv.EntryPoint "TaskEXT" @emit_mesh_tasks
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.4, [MeshShadingEXT], [SPV_EXT_mesh_shader]> {
    spirv.func @emit_mesh_tasks() "None" {
      %cst1_i32 = spirv.Constant 1 : i32
      spirv.EXT.EmitMeshTasks %cst1_i32, %cst1_i32, %cst1_i32 : i32, i32, i32
    }
    spirv.func @set_mesh_outputs(%arg0: i32, %arg1: i32) "None" {
      spirv.EXT.SetMeshOutputs %arg0, %arg1 : i32, i32
      spirv.Return
    }
    spirv.EntryPoint "TaskEXT" @emit_mesh_tasks
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.4, [MeshShadingEXT], [SPV_EXT_mesh_shader]>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "emit_mesh_tasks"}> ({
      %0 = "spirv.Constant"() <{value = 1 : i32}> : () -> i32
      "spirv.EXT.EmitMeshTasks"(%0, %0, %0) : (i32, i32, i32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32, i32) -> (), sym_name = "set_mesh_outputs"}> ({
    ^bb0(%arg0: i32, %arg1: i32):
      "spirv.EXT.SetMeshOutputs"(%arg0, %arg1) : (i32, i32) -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.EntryPoint"() <{execution_model = #spirv.execution_model<TaskEXT>, fn = @emit_mesh_tasks, interface = []}> : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
