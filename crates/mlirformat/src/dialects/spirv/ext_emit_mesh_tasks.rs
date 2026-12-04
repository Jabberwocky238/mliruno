#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.EXT.EmitMeshTasks`: Defines the grid size of subsequent mesh shader workgroups to generate upon     completion of the task shader workgroup.
///
/// Defines the grid size of subsequent mesh shader workgroups to generate upon
/// completion of the task shader workgroup.
///
/// Group Count X Y Z must each be a 32-bit unsigned integer value. They
/// configure the number of local workgroups in each respective dimensions for the
/// launch of child mesh tasks. See Vulkan API specification for more detail.
///
/// Payload is an optional pointer to the payload structure to pass to the
/// generated mesh shader invocations. Payload must be the result of an OpVariable
/// with a storage class of TaskPayloadWorkgroupEXT.
///
/// The arguments are taken from the first invocation in each workgroup.
/// Behaviour is undefined if any invocation terminates without executing this
/// instruction, or if any invocation executes this instruction in non-uniform
/// control flow.
///
/// This instruction also serves as an OpControlBarrier instruction, and also
/// performs and adheres to the description and semantics of an OpControlBarrier
/// instruction with the Execution and Memory operands set to Workgroup and the
/// Semantics operand set to a combination of WorkgroupMemory and AcquireRelease.
///
/// Ceases all further processing: Only instructions executed before
/// OpEmitMeshTasksEXT have observable side effects.
///
/// This instruction must be the last instruction in a block.
///
/// This instruction is only valid in the TaskEXT Execution Model.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// spirv.EmitMeshTasksEXT %x, %y, %z : i32, i32, i32
/// spirv.EmitMeshTasksEXT %x, %x, %z, %payload : i32, i32, i32, !spirv.ptr<i32, TaskPayloadWorkgroupEXT>
/// ```
#[mlir::op(
    "spirv.EXT.EmitMeshTasks",
    format = "$group_count_x `,` $group_count_y `,` $group_count_z (`,` $payload^)? attr-dict `:` type($group_count_x, $group_count_y, $group_count_z, $payload)",
    traits(IsTerminator),
    types(
        "group_count_x" = Tp::Or(&[
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(32),
                Some(Sign::Unsigned)
            )
        ]),
        "group_count_y" = Tp::Or(&[
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(32),
                Some(Sign::Unsigned)
            )
        ]),
        "group_count_z" = Tp::Or(&[
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(32),
                Some(Sign::Unsigned)
            )
        ]),
        "payload" = Tp::Dialect("spirv.ptr")
    )
)]
pub struct EXTEmitMeshTasksOp<'a> {
    #[slot(group_count_x_ty)]
    pub group_count_x: ValueId,
    #[slot(group_count_y_ty)]
    pub group_count_y: ValueId,
    #[slot(group_count_z_ty)]
    pub group_count_z: ValueId,
    #[slot(payload_ty)]
    pub payload: Vec<ValueId>,
    pub group_count_x_ty: Type<'a>,
    pub group_count_y_ty: Type<'a>,
    pub group_count_z_ty: Type<'a>,
    pub payload_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept ext_emitmeshtasks_accept_0 {
            input: r#"func.func @emit_mesh_tasks(%0 : i32) {
  spirv.EXT.EmitMeshTasks %0, %0, %0 : i32, i32, i32
}

func.func @emit_mesh_tasks_payload(%0 : i32, %1 : !spirv.ptr<i32, TaskPayloadWorkgroupEXT>) {
  spirv.EXT.EmitMeshTasks %0, %0, %0, %1 : i32, i32, i32, !spirv.ptr<i32, TaskPayloadWorkgroupEXT>
}
"#,
            custom: r#"module {
  func.func @emit_mesh_tasks(%arg0: i32) {
    spirv.EXT.EmitMeshTasks %arg0, %arg0, %arg0 : i32, i32, i32
  }
  func.func @emit_mesh_tasks_payload(%arg0: i32, %arg1: !spirv.ptr<i32, TaskPayloadWorkgroupEXT>) {
    spirv.EXT.EmitMeshTasks %arg0, %arg0, %arg0, %arg1 : i32, i32, i32, !spirv.ptr<i32, TaskPayloadWorkgroupEXT>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "emit_mesh_tasks"}> ({
  ^bb0(%arg2: i32):
    "spirv.EXT.EmitMeshTasks"(%arg2, %arg2, %arg2) : (i32, i32, i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, !spirv.ptr<i32, TaskPayloadWorkgroupEXT>) -> (), sym_name = "emit_mesh_tasks_payload"}> ({
  ^bb0(%arg0: i32, %arg1: !spirv.ptr<i32, TaskPayloadWorkgroupEXT>):
    "spirv.EXT.EmitMeshTasks"(%arg0, %arg0, %arg0, %arg1) : (i32, i32, i32, !spirv.ptr<i32, TaskPayloadWorkgroupEXT>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept ext_emitmeshtasks_accept_1 {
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
        accept ext_emitmeshtasks_accept_2 {
            input: r#"spirv.module Logical GLSL450 requires #spirv.vce<v1.4, [MeshShadingEXT], [SPV_EXT_mesh_shader]> {
  spirv.GlobalVariable @payload : !spirv.ptr<i32, TaskPayloadWorkgroupEXT>
  spirv.func @emit_mesh_tasks_payload() "None" {
    %0 = spirv.Constant 1 : i32
    %1 = spirv.mlir.addressof @payload : !spirv.ptr<i32, TaskPayloadWorkgroupEXT>
    spirv.EXT.EmitMeshTasks %0, %0, %0, %1 : i32, i32, i32, !spirv.ptr<i32, TaskPayloadWorkgroupEXT>
  }
  spirv.EntryPoint "TaskEXT" @emit_mesh_tasks_payload, @payload
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.4, [MeshShadingEXT], [SPV_EXT_mesh_shader]> {
    spirv.GlobalVariable @payload : !spirv.ptr<i32, TaskPayloadWorkgroupEXT>
    spirv.func @emit_mesh_tasks_payload() "None" {
      %cst1_i32 = spirv.Constant 1 : i32
      %payload_addr = spirv.mlir.addressof @payload : !spirv.ptr<i32, TaskPayloadWorkgroupEXT>
      spirv.EXT.EmitMeshTasks %cst1_i32, %cst1_i32, %cst1_i32, %payload_addr : i32, i32, i32, !spirv.ptr<i32, TaskPayloadWorkgroupEXT>
    }
    spirv.EntryPoint "TaskEXT" @emit_mesh_tasks_payload, @payload
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.4, [MeshShadingEXT], [SPV_EXT_mesh_shader]>}> ({
    "spirv.GlobalVariable"() <{sym_name = "payload", type = !spirv.ptr<i32, TaskPayloadWorkgroupEXT>}> : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "emit_mesh_tasks_payload"}> ({
      %0 = "spirv.Constant"() <{value = 1 : i32}> : () -> i32
      %1 = "spirv.mlir.addressof"() <{variable = @payload}> : () -> !spirv.ptr<i32, TaskPayloadWorkgroupEXT>
      "spirv.EXT.EmitMeshTasks"(%0, %0, %0, %1) : (i32, i32, i32, !spirv.ptr<i32, TaskPayloadWorkgroupEXT>) -> ()
    }) : () -> ()
    "spirv.EntryPoint"() <{execution_model = #spirv.execution_model<TaskEXT>, fn = @emit_mesh_tasks_payload, interface = [@payload]}> : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify ext_emitmeshtasks_reject_verify_3 {
            input: r#"func.func @emit_mesh_tasks_wrong_payload(%0 : i32, %1 : !spirv.ptr<i32, Image>) {
  spirv.EXT.EmitMeshTasks %0, %0, %0, %1 : i32, i32, i32, !spirv.ptr<i32, Image>
}
"#,
            error: r#"'spirv.EXT.EmitMeshTasks' op payload must be a variable with a storage class of TaskPayloadWorkgroupEXT"#,
        }
    }
}
