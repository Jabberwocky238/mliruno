#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.mbarrier.test.wait`: MBarrier Non-Blocking Test Wait Operation
///
/// The `nvvm.mbarrier.test.wait` operation performs a non-blocking test for the
/// completion of a specific phase of an *mbarrier object*. It uses the default
/// `.acquire.cta` semantics. This acquire pattern establishes memory ordering for
/// operations occurring in program order after this wait instruction by making
/// operations from other threads in the CTA visible to subsequent operations in the current
/// thread. When this wait completes, it synchronizes with the corresponding release
/// pattern from the `mbarrier.arrive` operation, establishing memory ordering within
/// the CTA.
///
/// This operation tests whether the mbarrier phase specified by the state operand
/// has completed. It is a non-blocking instruction that immediately returns the
/// completion status without suspending the executing thread.
///
/// The operation takes the following operands:
/// - `addr`: A pointer to the memory location of the *mbarrier object*. Uses generic
///   addressing, but the address must still be in the shared memory space.
/// - `stateOrPhase`: This argument represents a `state` when it is a 64-bit value
///   and represents a `phase` when it is a 32-bit value. The `state` is an opaque
///   value returned by a previous `mbarrier.arrive` operation on the same
///   *mbarrier object* during the current or immediately preceding phase.
///   The `phase` is an integer specifying the phase parity (0 or 1).
///   Even phases have parity 0, odd phases have parity 1.
/// - `scope`: This specifies the set of threads that directly observe the memory
///   synchronizing effect of the `mbarrier.test.wait` operation.
/// - `relaxed`: When set to true, the `arrive` operation has relaxed memory semantics
///   and does not provide any ordering or visibility guarantees.
///
/// The operation returns a boolean value indicating whether the specified phase
/// has completed:
/// - `true`: The immediately preceding phase has completed
/// - `false`: The phase is still incomplete (current phase)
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
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/#parallel-synchronization-and-communication-instructions-mbarrier-test-wait-try-wait)
#[mlir::op(
    "nvvm.mbarrier.test.wait",
    format = "$addr `,` $stateOrPhase attr-dict `:` qualified(type($addr)) `,` qualified(type($stateOrPhase)) `->` type($res)",
    results(res),
    ods(
        "scope" = C::DialectCases(
            "nvvm.mem_scope",
            Pick::OneOf(&[
                "cta",
                "cluster",
                "gpu",
                "sys"
            ])
        ),
        "relaxed" = C::Bool
    ),
    kinds(results = [K::Integer]),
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
        "stateOrPhase" = Tp::Or(&[
            Tp::Int(
                Some(64),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            )
        ]),
        "res" = Tp::Int(
            Some(1),
            Some(Sign::Signless)
        )
    )
)]
pub struct MBarrierTestWaitOp<'a> {
    #[slot(addr_ty)]
    pub addr: ValueId,
    #[slot(state_or_phase_ty, name = "stateOrPhase")]
    pub state_or_phase: ValueId,
    #[attr(dialect = "nvvm.mem_scope", default = "<cta>")]
    pub scope: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub relaxed: Option<Attribute<'a>>,
    pub addr_ty: Type<'a>,
    pub state_or_phase_ty: Type<'a>,
    #[dtype(is = i1)]
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept mbarrier_test_wait_upstream {
            input: r#"llvm.func @mbarrier_test_wait_state(%barrier: !llvm.ptr, %state : i64) {
  %0 = nvvm.mbarrier.test.wait %barrier, %state : !llvm.ptr, i64 -> i1
  %1 = nvvm.mbarrier.test.wait %barrier, %state {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr, i64 -> i1

  %2 = nvvm.mbarrier.test.wait %barrier, %state {relaxed = true} : !llvm.ptr, i64 -> i1
  %3 = nvvm.mbarrier.test.wait %barrier, %state {relaxed = true, scope = #nvvm.mem_scope<cluster>} : !llvm.ptr, i64 -> i1
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @mbarrier_test_wait_state(%arg0: !llvm.ptr, %arg1: i64) {
    %0 = nvvm.mbarrier.test.wait %arg0, %arg1 : !llvm.ptr, i64 -> i1
    %1 = nvvm.mbarrier.test.wait %arg0, %arg1 {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr, i64 -> i1
    %2 = nvvm.mbarrier.test.wait %arg0, %arg1 {relaxed = true} : !llvm.ptr, i64 -> i1
    %3 = nvvm.mbarrier.test.wait %arg0, %arg1 {relaxed = true, scope = #nvvm.mem_scope<cluster>} : !llvm.ptr, i64 -> i1
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i64)>, linkage = #llvm.linkage<external>, sym_name = "mbarrier_test_wait_state", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: i64):
    %0 = "nvvm.mbarrier.test.wait"(%arg0, %arg1) <{relaxed = false, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr, i64) -> i1
    %1 = "nvvm.mbarrier.test.wait"(%arg0, %arg1) <{relaxed = false, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr, i64) -> i1
    %2 = "nvvm.mbarrier.test.wait"(%arg0, %arg1) <{relaxed = true, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr, i64) -> i1
    %3 = "nvvm.mbarrier.test.wait"(%arg0, %arg1) <{relaxed = true, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr, i64) -> i1
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
