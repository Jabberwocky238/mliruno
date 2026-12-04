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
#[mlir::op(
    "spirv.INTEL.ControlBarrierWait",
    format = "$execution_scope $memory_scope $memory_semantics attr-dict",
    ods(
        "execution_scope" = C::DialectCases(
            "spirv.scope",
            Pick::OneOf(&[
                "CrossDevice",
                "Device",
                "Workgroup",
                "Subgroup",
                "Invocation",
                "QueueFamily",
                "ShaderCallKHR"
            ])
        ),
        "memory_scope" = C::DialectCases(
            "spirv.scope",
            Pick::OneOf(&[
                "CrossDevice",
                "Device",
                "Workgroup",
                "Subgroup",
                "Invocation",
                "QueueFamily",
                "ShaderCallKHR"
            ])
        ),
        "memory_semantics" = C::Dialect("spirv.memory_semantics")
    )
)]
pub struct INTELControlBarrierWaitOp<'a> {
    #[attr(dialect = "spirv.scope")]
    pub execution_scope: Attribute<'a>,
    #[attr(dialect = "spirv.scope")]
    pub memory_scope: Attribute<'a>,
    #[attr(dialect = "spirv.memory_semantics")]
    pub memory_semantics: Attribute<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intel_controlbarrierwait_accept_0 {
            input: r#"spirv.func @split_barrier() "None" {
  spirv.INTEL.ControlBarrierArrive <Workgroup> <Device> <Acquire|UniformMemory>
  spirv.INTEL.ControlBarrierWait <Workgroup> <Device> <Acquire|UniformMemory>
  spirv.Return
}
"#,
            custom: r#"module {
  spirv.func @split_barrier() "None" {
    spirv.INTEL.ControlBarrierArrive <Workgroup> <Device> <Acquire|UniformMemory>
    spirv.INTEL.ControlBarrierWait <Workgroup> <Device> <Acquire|UniformMemory>
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "split_barrier"}> ({
    "spirv.INTEL.ControlBarrierArrive"() <{execution_scope = #spirv.scope<Workgroup>, memory_scope = #spirv.scope<Device>, memory_semantics = #spirv.memory_semantics<Acquire|UniformMemory>}> : () -> ()
    "spirv.INTEL.ControlBarrierWait"() <{execution_scope = #spirv.scope<Workgroup>, memory_scope = #spirv.scope<Device>, memory_semantics = #spirv.memory_semantics<Acquire|UniformMemory>}> : () -> ()
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept intel_controlbarrierwait_accept_1 {
            input: r#"spirv.func @split_barrier() "None" {
  spirv.INTEL.ControlBarrierArrive <Workgroup> <Workgroup> <CrossWorkgroupMemory|WorkgroupMemory>

  spirv.INTEL.ControlBarrierWait <Workgroup> <Workgroup> <WorkgroupMemory>
  spirv.Return
}
"#,
            custom: r#"module {
  spirv.func @split_barrier() "None" {
    spirv.INTEL.ControlBarrierArrive <Workgroup> <Workgroup> <WorkgroupMemory|CrossWorkgroupMemory>
    spirv.INTEL.ControlBarrierWait <Workgroup> <Workgroup> <WorkgroupMemory>
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "split_barrier"}> ({
    "spirv.INTEL.ControlBarrierArrive"() <{execution_scope = #spirv.scope<Workgroup>, memory_scope = #spirv.scope<Workgroup>, memory_semantics = #spirv.memory_semantics<WorkgroupMemory|CrossWorkgroupMemory>}> : () -> ()
    "spirv.INTEL.ControlBarrierWait"() <{execution_scope = #spirv.scope<Workgroup>, memory_scope = #spirv.scope<Workgroup>, memory_semantics = #spirv.memory_semantics<WorkgroupMemory>}> : () -> ()
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept intel_controlbarrierwait_accept_2 {
            input: r#"spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage, SplitBarrierINTEL], [SPV_INTEL_split_barrier]> {
  spirv.func @split_barrier() "None" {
    spirv.INTEL.ControlBarrierArrive <Workgroup> <Device> <Acquire|UniformMemory>
    spirv.INTEL.ControlBarrierWait <Workgroup> <Device> <Acquire|UniformMemory>
    spirv.Return
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage, SplitBarrierINTEL], [SPV_INTEL_split_barrier]> {
    spirv.func @split_barrier() "None" {
      spirv.INTEL.ControlBarrierArrive <Workgroup> <Device> <Acquire|UniformMemory>
      spirv.INTEL.ControlBarrierWait <Workgroup> <Device> <Acquire|UniformMemory>
      spirv.Return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.0, [Shader, Linkage, SplitBarrierINTEL], [SPV_INTEL_split_barrier]>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "split_barrier"}> ({
      "spirv.INTEL.ControlBarrierArrive"() <{execution_scope = #spirv.scope<Workgroup>, memory_scope = #spirv.scope<Device>, memory_semantics = #spirv.memory_semantics<Acquire|UniformMemory>}> : () -> ()
      "spirv.INTEL.ControlBarrierWait"() <{execution_scope = #spirv.scope<Workgroup>, memory_scope = #spirv.scope<Device>, memory_semantics = #spirv.memory_semantics<Acquire|UniformMemory>}> : () -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
