#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.bar.warp.sync`: Warp Barrier Synchronization Op
///
/// The `nvvm.bar.warp.sync` operation performs barrier synchronization for threads
/// within a warp.
///
/// This operation causes the executing thread to wait until all threads corresponding
/// to the `mask` operand have executed a `bar.warp.sync` with the same mask value
/// before resuming execution.
///
/// The `mask` operand specifies the threads participating in the barrier, where each
/// bit position corresponds to the thread's lane ID within the warp. Only threads with
/// their corresponding bit set in the mask participate in the barrier synchronization.
///
/// **Important constraints**:
/// - The behavior is undefined if the executing thread is not included in the mask
///   (i.e., the bit corresponding to the thread's lane ID is not set)
/// - For compute capability sm_6x or below, all threads in the mask must execute
///   the same `bar.warp.sync` instruction in convergence
///
/// This operation also guarantees memory ordering among participating threads.
/// Threads within the warp that wish to communicate via memory can store to memory,
/// execute `bar.warp.sync`, and then safely read values stored by other threads
/// in the warp.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#parallel-synchronization-and-communication-instructions-bar-warp-sync)
#[mlir::op(
    "nvvm.bar.warp.sync",
    format = "$mask attr-dict `:` type($mask)",
    kinds(operands = [K::Integer]),
    types("mask" = Tp::Int(
        Some(32),
        Some(Sign::Signless)
    ))
)]
pub struct SyncWarpOp<'a> {
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[dtype(is = i32)]
    pub mask_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept bar_warp_sync_written {
            input: r#"func.func @f(%a0: i32) {
  "nvvm.bar.warp.sync"(%a0) : (i32) -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i32) {
    nvvm.bar.warp.sync %arg0 : i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32):
    "nvvm.bar.warp.sync"(%arg0) : (i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
