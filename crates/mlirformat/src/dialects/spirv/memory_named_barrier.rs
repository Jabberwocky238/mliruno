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
#[mlir::op(
    "spirv.MemoryNamedBarrier",
    format = "$named_barrier `,` $memory_scope `,` $memory_semantics attr-dict `:` type($named_barrier)",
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
    ),
    types("named_barrier" = Tp::Dialect("spirv.named_barrier"))
)]
pub struct MemoryNamedBarrierOp<'a> {
    #[slot(named_barrier_ty)]
    pub named_barrier: ValueId,
    #[attr(dialect = "spirv.scope")]
    pub memory_scope: Attribute<'a>,
    #[attr(dialect = "spirv.memory_semantics")]
    pub memory_semantics: Attribute<'a>,
    pub named_barrier_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept memorynamedbarrier_accept_0 {
            input: r#"func.func @memory_named_barrier(%member_count : i32) -> () {
  %nb = spirv.NamedBarrierInitialize %member_count : i32 -> !spirv.named_barrier
  spirv.MemoryNamedBarrier %nb, <Workgroup>, <AcquireRelease|WorkgroupMemory> : !spirv.named_barrier
  return
}
"#,
            custom: r#"module {
  func.func @memory_named_barrier(%arg0: i32) {
    %0 = spirv.NamedBarrierInitialize %arg0 : i32 -> !spirv.named_barrier
    spirv.MemoryNamedBarrier %0, <Workgroup>, <AcquireRelease|WorkgroupMemory> : !spirv.named_barrier
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "memory_named_barrier"}> ({
  ^bb0(%arg0: i32):
    %0 = "spirv.NamedBarrierInitialize"(%arg0) : (i32) -> !spirv.named_barrier
    "spirv.MemoryNamedBarrier"(%0) <{memory_scope = #spirv.scope<Workgroup>, memory_semantics = #spirv.memory_semantics<AcquireRelease|WorkgroupMemory>}> : (!spirv.named_barrier) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept memorynamedbarrier_accept_1 {
            input: r#"spirv.module Physical64 OpenCL requires #spirv.vce<v1.1, [Kernel, Addresses, NamedBarrier, Linkage], []> {
  spirv.func @named_barrier(%subgroup_count : i32) -> () "None" {
    %nb = spirv.NamedBarrierInitialize %subgroup_count : i32 -> !spirv.named_barrier
    spirv.MemoryNamedBarrier %nb, <Workgroup>, <AcquireRelease|WorkgroupMemory> : !spirv.named_barrier
    spirv.Return
  }
}
"#,
            custom: r#"module {
  spirv.module Physical64 OpenCL requires #spirv.vce<v1.1, [Kernel, Addresses, NamedBarrier, Linkage], []> {
    spirv.func @named_barrier(%arg0: i32) "None" {
      %0 = spirv.NamedBarrierInitialize %arg0 : i32 -> !spirv.named_barrier
      spirv.MemoryNamedBarrier %0, <Workgroup>, <AcquireRelease|WorkgroupMemory> : !spirv.named_barrier
      spirv.Return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Physical64>, memory_model = #spirv.memory_model<OpenCL>, vce_triple = #spirv.vce<v1.1, [Kernel, Addresses, NamedBarrier, Linkage], []>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32) -> (), sym_name = "named_barrier"}> ({
    ^bb0(%arg0: i32):
      %0 = "spirv.NamedBarrierInitialize"(%arg0) : (i32) -> !spirv.named_barrier
      "spirv.MemoryNamedBarrier"(%0) <{memory_scope = #spirv.scope<Workgroup>, memory_semantics = #spirv.memory_semantics<AcquireRelease|WorkgroupMemory>}> : (!spirv.named_barrier) -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
