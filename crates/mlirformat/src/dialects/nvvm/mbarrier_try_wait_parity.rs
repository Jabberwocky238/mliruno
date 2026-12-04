#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.mbarrier.try_wait.parity`: MBarrier Potentially-Blocking Try Wait with Phase Parity
///
/// The `nvvm.mbarrier.try_wait.parity` operation performs a potentially-blocking
/// test for the completion of a specific phase of an *mbarrier object* using phase
/// parity. It uses the default `.acquire.cta` semantics. This acquire pattern
/// establishes memory ordering for operations occurring in program order after this
/// wait instruction by making operations from other threads in the CTA visible to subsequent
/// operations in the current thread. When this wait completes, it synchronizes with
/// the corresponding release pattern from the `mbarrier.arrive` operation, establishing
/// memory ordering within the CTA.
///
/// This operation waits for the completion of the mbarrier phase indicated by the
/// phase parity. While it uses the underlying PTX `mbarrier.try_wait.parity`
/// instruction, this MLIR operation generates a loop that enforces the test to
/// complete before continuing execution, ensuring the barrier phase is actually
/// completed rather than potentially timing out.
///
/// The operation takes the following operands:
/// - `addr`: A pointer to the memory location of the *mbarrier object*. Uses generic
///   addressing, but the address must still be in the shared memory space.
/// - `phase`: An integer specifying the phase parity (0 or 1). Even phases
///   have parity 0, odd phases have parity 1.
/// - `ticks`: An unsigned integer specifying the suspend time hint in
///   nanoseconds. This may be used instead of the system-dependent time limit.
///
/// **Memory ordering guarantees**: When this wait returns true, the following
/// ordering guarantees hold:
///
/// 1. All memory accesses (except async operations) requested prior to
///    `mbarrier.arrive` having release semantics by participating CTA threads
///    are visible to the executing thread.
/// 2. All `cp.async` operations requested prior to `cp.async.mbarrier.arrive`
///    by participating CTA threads are visible to the executing thread.
/// 3. All `cp.async.bulk` operations using the same *mbarrier object* requested
///    prior to `mbarrier.arrive` having release semantics by participating CTA
///    threads are visible to the executing thread.
/// 4. Memory accesses requested after this wait are not visible to memory
///    accesses performed prior to `mbarrier.arrive` by other participating
///    threads.
/// 5. No ordering guarantee exists for memory accesses by the same thread
///    between `mbarrier.arrive` and this wait.
///
/// **Implementation behavior**:
/// This operation generates a PTX loop that repeatedly calls the underlying
/// `mbarrier.try_wait.parity` instruction until the barrier phase completes.
/// Unlike the raw PTX instruction which may return without completion after a
/// timeout, this MLIR operation guarantees completion by continuing to loop until
/// the specified phase is reached.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/#parallel-synchronization-and-communication-instructions-mbarrier-test-wait-try-wait)
#[mlir::op(
    "nvvm.mbarrier.try_wait.parity",
    format = "$addr `,` $phase `,` $ticks attr-dict `:` qualified(type($addr)) `,` qualified(type($phase)) `,` qualified(type($ticks))",
    kinds(operands = [
        K::Any,
        K::Integer,
        K::Integer
    ]),
    types(
        "addr" = Tp::Or(&[
            Tp::And(&[
                Tp::Dialect("llvm.ptr"),
                Tp::AddressSpace(0)
            ]),
            Tp::And(&[
                Tp::Dialect("llvm.ptr"),
                Tp::AddressSpace(3)
            ])
        ]),
        "phase" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "ticks" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        )
    )
)]
pub struct MBarrierTryWaitParityOp<'a> {
    #[slot(addr_ty)]
    pub addr: ValueId,
    #[slot(phase_ty)]
    pub phase: ValueId,
    #[slot(ticks_ty)]
    pub ticks: ValueId,
    pub addr_ty: Type<'a>,
    #[dtype(is = i32)]
    pub phase_ty: Type<'a>,
    #[dtype(is = i32)]
    pub ticks_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept mbarrier_try_wait_parity_written {
            input: r#"func.func @f(%a0: !llvm.ptr, %a1: i32, %a2: i32) {
  "nvvm.mbarrier.try_wait.parity"(%a0, %a1, %a2) : (!llvm.ptr, i32, i32) -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !llvm.ptr, %arg1: i32, %arg2: i32) {
    nvvm.mbarrier.try_wait.parity %arg0, %arg1, %arg2 : !llvm.ptr, i32, i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr, i32, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: i32, %arg2: i32):
    "nvvm.mbarrier.try_wait.parity"(%arg0, %arg1, %arg2) : (!llvm.ptr, i32, i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
