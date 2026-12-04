#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.MemoryNamedBarrier`: Wait on a named barrier and apply a memory barrier.
///
/// Wait for other invocations of this module to reach the current point
/// of execution.
///
/// Named Barrier must be the type OpTypeNamedBarrier.
///
/// If Semantics is not None, this instruction also serves as an
/// OpMemoryBarrier instruction, and also performs and adheres to the
/// description and semantics of an OpMemoryBarrier instruction with the
/// same Memory and Semantics operands. This allows atomically specifying
/// both a control barrier and a memory barrier (that is, without needing
/// two instructions). If Semantics is None, Memory is ignored.
///
/// Capability: NamedBarrier
///
/// Missing before version 1.1.
///
/// #### Example:
///
/// ```mlir
/// spirv.MemoryNamedBarrier %nb, <Workgroup>, <AcquireRelease|WorkgroupMemory>
///     : !spirv.named_barrier
/// ```
#[mlir::op("spirv.MemoryNamedBarrier", format = "$named_barrier `,` $memory_scope `,` $memory_semantics attr-dict `:` type($named_barrier)", ods("memory_scope" = C::DialectCases("spirv.scope", Pick::OneOf(&["CrossDevice", "Device", "Workgroup", "Subgroup", "Invocation", "QueueFamily", "ShaderCallKHR"])), "memory_semantics" = C::Dialect("spirv.memory_semantics")))]
pub struct MemoryNamedBarrierOp<'a> {
    #[slot(named_barrier_ty)]
    pub named_barrier: ValueId,
    #[attr(dialect = "spirv.scope")]
    pub memory_scope: Attribute<'a>,
    #[attr(dialect = "spirv.memory_semantics")]
    pub memory_semantics: Attribute<'a>,
    pub named_barrier_ty: Type<'a>,
}
