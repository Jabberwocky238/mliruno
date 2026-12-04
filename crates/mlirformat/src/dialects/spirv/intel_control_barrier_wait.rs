#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.INTEL.ControlBarrierWait`: See extension SPV_INTEL_split_barrier
///
/// Waits for other invocations of this module to arrive at a split control
/// barrier.
///
/// When `Execution` is `Workgroup` or larger, behavior is undefined unless all
/// invocations within `Execution` execute the same dynamic instance of this
/// instruction. When `Execution` is `Subgroup` or `Invocation`, the behavior of
/// this instruction in non-uniform control flow is defined by the client API.
///
/// If `Semantics` is not `None`, this instruction also serves as the end of a
/// memory barrier similar to an `OpMemoryBarrier` instruction with the same
/// `Memory` and `Semantics` operands. This ensures that memory accesses issued
/// before arriving at the split barrier are observed before memory accesses
/// issued after this instruction. This control is ensured only for memory
/// accesses issued by this invocation and observed by another invocation
/// executing within `Memory` scope. This allows atomically specifying both a
/// control barrier and a memory barrier (that is, without needing two
/// instructions). If `Semantics` is `None`, `Memory` is ignored.
///
/// #### Example:
///
/// ```mlir
/// spirv.ControlBarrierWait <Workgroup> <Device> <Acquire|UniformMemory>
/// ```
#[mlir::op("spirv.INTEL.ControlBarrierWait", format = "$execution_scope $memory_scope $memory_semantics attr-dict", ods("execution_scope" = C::DialectCases("spirv.scope", Pick::OneOf(&["CrossDevice", "Device", "Workgroup", "Subgroup", "Invocation", "QueueFamily", "ShaderCallKHR"])), "memory_scope" = C::DialectCases("spirv.scope", Pick::OneOf(&["CrossDevice", "Device", "Workgroup", "Subgroup", "Invocation", "QueueFamily", "ShaderCallKHR"])), "memory_semantics" = C::Dialect("spirv.memory_semantics")))]
pub struct INTELControlBarrierWaitOp<'a> {
    #[attr(dialect = "spirv.scope")]
    pub execution_scope: Attribute<'a>,
    #[attr(dialect = "spirv.scope")]
    pub memory_scope: Attribute<'a>,
    #[attr(dialect = "spirv.memory_semantics")]
    pub memory_semantics: Attribute<'a>,
}
