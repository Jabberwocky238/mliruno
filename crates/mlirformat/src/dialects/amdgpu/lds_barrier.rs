#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.lds_barrier`: Barrier that includes a wait for LDS memory operations.
///
/// **DEPRECATION NOTICE**: Unless you need the inline-assembly-based workaround
/// for gfx908/MI-100, you should represent this pattern with the equivalent
///
/// ```mlir
/// gpu.barrier memfence [#gpu.address_space<workgroup>]
/// ```
///
/// instead.
///
/// `amdgpu.lds_barrier` is both a barrier (all workitems in a workgroup must reach
/// the barrier before any of them may proceed past it) and a wait for all
/// operations that affect the Local Data Store (LDS) issued from that workgroup
/// to complete before the workgroup may continue. Since the LDS is per-workgroup
/// memory, this barrier may be used, for example, to ensure all workitems have
/// written data to LDS before any workitem attempts to read from it.
///
/// Note that `lds_barrier` does **not** force reads to or from global memory
/// to complete before execution continues. Therefore, it should be used when
/// operations on global memory can be issued far in advance of when their results
/// are used (for example, by writing them to LDS).
///
/// WARNING: On architectures that do not support the BackOffBarrier feature,
/// (those which will implement this barrier by emitting inline assembly),
/// use of this operation will impede the usabiliity of memory watches (including
/// breakpoints set on variables) when debugging.
#[mlir::op(
    "amdgpu.lds_barrier",
    format = "attr-dict"
)]
pub struct LDSBarrierOp<'a> {
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept lds_barrier_accept_0 {
            input: r#"func.func @erase_barriers() {
  amdgpu.lds_barrier
  amdgpu.lds_barrier
  return
}
"#,
            custom: r#"module {
  func.func @erase_barriers() {
    amdgpu.lds_barrier
    amdgpu.lds_barrier
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "erase_barriers"}> ({
    "amdgpu.lds_barrier"() : () -> ()
    "amdgpu.lds_barrier"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
