#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.NamedBarrierInitialize`: Initialize a named barrier with a subgroup count.
///
/// Declare a new named-barrier object.
///
/// Result Type must be the type OpTypeNamedBarrier.
///
/// Subgroup Count must be a 32-bit integer type scalar representing the
/// number of subgroups that must reach the current point of execution.
///
/// Capability: NamedBarrier
///
/// Missing before version 1.1.
///
/// #### Example:
///
/// ```mlir
/// %nb = spirv.NamedBarrierInitialize %subgroup_count : i32 -> !spirv.named_barrier
/// ```
#[mlir::op(
    "spirv.NamedBarrierInitialize",
    format = "$subgroup_count attr-dict `:` type($subgroup_count) `->` type($result)",
    results(result),
    kinds(operands = [K::Integer]),
    types(
        "subgroup_count" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "result" = Tp::Dialect("spirv.named_barrier")
    )
)]
pub struct NamedBarrierInitializeOp<'a> {
    #[slot(subgroup_count_ty)]
    pub subgroup_count: ValueId,
    #[dtype(is = i32)]
    pub subgroup_count_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept namedbarrierinitialize_accept_0 {
            input: r#"func.func @named_barrier_initialize(%member_count : i32) -> () {
  %nb = spirv.NamedBarrierInitialize %member_count : i32 -> !spirv.named_barrier
  return
}
"#,
            custom: r#"module {
  func.func @named_barrier_initialize(%arg0: i32) {
    %0 = spirv.NamedBarrierInitialize %arg0 : i32 -> !spirv.named_barrier
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "named_barrier_initialize"}> ({
  ^bb0(%arg0: i32):
    %0 = "spirv.NamedBarrierInitialize"(%arg0) : (i32) -> !spirv.named_barrier
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept namedbarrierinitialize_accept_1 {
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
        accept namedbarrierinitialize_accept_2 {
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
