#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.ControlBarrier`: Wait for other invocations of this module to reach the current point of     execution.
///
/// All invocations of this module within Execution scope must reach this
/// point of execution before any invocation will proceed beyond it.
///
/// When Execution is Workgroup or larger, behavior is undefined if this
/// instruction is used in control flow that is non-uniform within
/// Execution. When Execution is Subgroup or Invocation, the behavior of
/// this instruction in non-uniform control flow is defined by the client
/// API.
///
/// If Semantics is not None, this instruction also serves as an
/// OpMemoryBarrier instruction, and must also perform and adhere to the
/// description and semantics of an OpMemoryBarrier instruction with the
/// same Memory and Semantics operands.  This allows atomically specifying
/// both a control barrier and a memory barrier (that is, without needing
/// two instructions). If Semantics is None, Memory is ignored.
///
/// Before version 1.3, it is only valid to use this instruction with
/// TessellationControl, GLCompute, or Kernel execution models. There is no
/// such restriction starting with version 1.3.
///
/// When used with the TessellationControl execution model, it also
/// implicitly synchronizes the Output Storage Class:  Writes to Output
/// variables performed by any invocation executed prior to a
/// OpControlBarrier will be visible to any other invocation after return
/// from that OpControlBarrier.
///
/// #### Example:
///
/// ```mlir
/// spirv.ControlBarrier <Workgroup>, <Device>, <Acquire|UniformMemory>
/// ```
#[mlir::op("spirv.ControlBarrier", format = "$execution_scope `,` $memory_scope `,` $memory_semantics attr-dict", ods("execution_scope" = C::DialectCases("spirv.scope", Pick::OneOf(&["CrossDevice", "Device", "Workgroup", "Subgroup", "Invocation", "QueueFamily", "ShaderCallKHR"])), "memory_scope" = C::DialectCases("spirv.scope", Pick::OneOf(&["CrossDevice", "Device", "Workgroup", "Subgroup", "Invocation", "QueueFamily", "ShaderCallKHR"])), "memory_semantics" = C::Dialect("spirv.memory_semantics")))]
pub struct ControlBarrierOp<'a> {
    #[attr(dialect = "spirv.scope")]
    pub execution_scope: Attribute<'a>,
    #[attr(dialect = "spirv.scope")]
    pub memory_scope: Attribute<'a>,
    #[attr(dialect = "spirv.memory_semantics")]
    pub memory_semantics: Attribute<'a>,
}
