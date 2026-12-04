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
#[mlir::op(
    "spirv.MemoryBarrier",
    format = "$memory_scope `,` $memory_semantics attr-dict",
    ods(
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
pub struct MemoryBarrierOp<'a> {
    #[attr(dialect = "spirv.scope")]
    pub memory_scope: Attribute<'a>,
    #[attr(dialect = "spirv.memory_semantics")]
    pub memory_semantics: Attribute<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept memorybarrier_accept_0 {
            input: r#"func.func @memory_barrier_1() -> () {
  spirv.MemoryBarrier <Workgroup>, <Acquire>
  return
}
"#,
            custom: r#"module {
  func.func @memory_barrier_1() {
    spirv.MemoryBarrier <Workgroup>, <Acquire>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "memory_barrier_1"}> ({
    "spirv.MemoryBarrier"() <{memory_scope = #spirv.scope<Workgroup>, memory_semantics = #spirv.memory_semantics<Acquire>}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept memorybarrier_accept_1 {
            input: r#"func.func @memory_barrier_0() -> () {
  spirv.MemoryBarrier <Device>, <Acquire|UniformMemory>
  return
}
"#,
            custom: r#"module {
  func.func @memory_barrier_0() {
    spirv.MemoryBarrier <Device>, <Acquire|UniformMemory>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "memory_barrier_0"}> ({
    "spirv.MemoryBarrier"() <{memory_scope = #spirv.scope<Device>, memory_semantics = #spirv.memory_semantics<Acquire|UniformMemory>}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept memorybarrier_accept_2 {
            input: r#"spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage], []> {
  spirv.func @memory_barrier_0() -> () "None" {
    spirv.MemoryBarrier <Device>, <Release|UniformMemory>
    spirv.Return
  }
  spirv.func @memory_barrier_1() -> () "None" {
    spirv.MemoryBarrier <Subgroup>, <AcquireRelease|SubgroupMemory>
    spirv.Return
  }
  spirv.func @control_barrier_0() -> () "None" {
    spirv.ControlBarrier <Device>, <Workgroup>, <Release|UniformMemory>
    spirv.Return
  }
  spirv.func @control_barrier_1() -> () "None" {
    spirv.ControlBarrier <Workgroup>, <Invocation>, <AcquireRelease|UniformMemory>
    spirv.Return
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage], []> {
    spirv.func @memory_barrier_0() "None" {
      spirv.MemoryBarrier <Device>, <Release|UniformMemory>
      spirv.Return
    }
    spirv.func @memory_barrier_1() "None" {
      spirv.MemoryBarrier <Subgroup>, <AcquireRelease|SubgroupMemory>
      spirv.Return
    }
    spirv.func @control_barrier_0() "None" {
      spirv.ControlBarrier <Device>, <Workgroup>, <Release|UniformMemory>
      spirv.Return
    }
    spirv.func @control_barrier_1() "None" {
      spirv.ControlBarrier <Workgroup>, <Invocation>, <AcquireRelease|UniformMemory>
      spirv.Return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.0, [Shader, Linkage], []>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "memory_barrier_0"}> ({
      "spirv.MemoryBarrier"() <{memory_scope = #spirv.scope<Device>, memory_semantics = #spirv.memory_semantics<Release|UniformMemory>}> : () -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "memory_barrier_1"}> ({
      "spirv.MemoryBarrier"() <{memory_scope = #spirv.scope<Subgroup>, memory_semantics = #spirv.memory_semantics<AcquireRelease|SubgroupMemory>}> : () -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "control_barrier_0"}> ({
      "spirv.ControlBarrier"() <{execution_scope = #spirv.scope<Device>, memory_scope = #spirv.scope<Workgroup>, memory_semantics = #spirv.memory_semantics<Release|UniformMemory>}> : () -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "control_barrier_1"}> ({
      "spirv.ControlBarrier"() <{execution_scope = #spirv.scope<Workgroup>, memory_scope = #spirv.scope<Invocation>, memory_semantics = #spirv.memory_semantics<AcquireRelease|UniformMemory>}> : () -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
