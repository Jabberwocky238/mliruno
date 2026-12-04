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
#[mlir::op("spirv.EXT.EmitMeshTasks", format = "$group_count_x `,` $group_count_y `,` $group_count_z (`,` $payload^)? attr-dict `:` type($group_count_x, $group_count_y, $group_count_z, $payload)", traits(IsTerminator))]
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
