#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.MemoryBarrier`: Control the order that memory accesses are observed.
///
/// Ensures that memory accesses issued before this instruction will be
/// observed before memory accesses issued after this instruction. This
/// control is ensured only for memory accesses issued by this invocation
/// and observed by another invocation executing within Memory scope. If the
/// Vulkan memory model is declared, this ordering only applies to memory
/// accesses that use the NonPrivatePointer memory operand or
/// NonPrivateTexel image operand.
///
/// Semantics declares what kind of memory is being controlled and what kind
/// of control to apply.
///
/// To execute both a memory barrier and a control barrier, see
/// OpControlBarrier.
///
/// #### Example:
///
/// ```mlir
/// spirv.MemoryBarrier "Device", "Acquire|UniformMemory"
/// ```
#[mlir::op("spirv.MemoryBarrier", format = "$memory_scope `,` $memory_semantics attr-dict", ods("memory_scope" = C::DialectCases("spirv.scope", Pick::OneOf(&["CrossDevice", "Device", "Workgroup", "Subgroup", "Invocation", "QueueFamily", "ShaderCallKHR"])), "memory_semantics" = C::Dialect("spirv.memory_semantics")))]
pub struct MemoryBarrierOp<'a> {
    #[attr(dialect = "spirv.scope")]
    pub memory_scope: Attribute<'a>,
    #[attr(dialect = "spirv.memory_semantics")]
    pub memory_semantics: Attribute<'a>,
}
