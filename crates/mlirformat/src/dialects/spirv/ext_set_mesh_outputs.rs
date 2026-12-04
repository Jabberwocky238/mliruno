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
#[mlir::op("spirv.EXT.SetMeshOutputs", format = "$vertex_count `,` $primitive_count attr-dict `:` qualified(type($vertex_count)) `,` qualified(type($primitive_count))")]
pub struct EXTSetMeshOutputsOp<'a> {
    #[slot(vertex_count_ty)]
    pub vertex_count: ValueId,
    #[slot(primitive_count_ty)]
    pub primitive_count: ValueId,
    pub vertex_count_ty: Type<'a>,
    pub primitive_count_ty: Type<'a>,
}
