#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.mbarrier.try_wait`: MBarrier try wait on state or phase with an optional timelimit
///
/// The `nvvm.mbarrier.try_wait` operation checks whether the specified
/// *mbarrier object* at `addr` has completed the given phase. Note that
/// unlike the `nvvm.mbarrier.test.wait` operation, the try_wait operation
/// is a potentially-blocking one. If the phase is not yet complete, the
/// calling thread may be suspended. A suspended thread resumes execution
/// once the phase completes or when a system-defined timeout occurs.
/// Optionally, the `ticks` operand can be used to provide a custom timeout
/// (in nanoseconds), overriding the system-defined one. The semantics of
/// this operation and its operands are otherwise similar to those of the
/// `nvvm.mbarrier.test.wait` Op.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/#parallel-synchronization-and-communication-instructions-mbarrier-test-wait-try-wait)
#[mlir::op(
    "nvvm.mbarrier.try_wait",
    format = "$addr `,` $stateOrPhase (`,` $ticks^)? attr-dict `:` type($addr, $stateOrPhase, $ticks) `->` type($res)",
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
        "ticks" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "res" = Tp::Int(
            Some(1),
            Some(Sign::Signless)
        )
    )
)]
pub struct MBarrierTryWaitOp<'a> {
    #[slot(addr_ty)]
    pub addr: ValueId,
    #[slot(state_or_phase_ty, name = "stateOrPhase")]
    pub state_or_phase: ValueId,
    #[slot(ticks_ty)]
    pub ticks: Vec<ValueId>,
    #[attr(dialect = "nvvm.mem_scope", default = "<cta>")]
    pub scope: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub relaxed: Option<Attribute<'a>>,
    pub addr_ty: Type<'a>,
    pub state_or_phase_ty: Type<'a>,
    #[dtype(is = i32)]
    pub ticks_ty: Type<'a>,
    #[dtype(is = i1)]
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept mbarrier_try_wait_upstream {
            input: r#"llvm.func @mbarrier_try_wait_phase(%barrier: !llvm.ptr, %phase : i32) {
  %0 = nvvm.mbarrier.try_wait %barrier, %phase : !llvm.ptr, i32 -> i1
  %1 = nvvm.mbarrier.try_wait %barrier, %phase {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr, i32 -> i1

  %2 = nvvm.mbarrier.try_wait %barrier, %phase {relaxed = true} : !llvm.ptr, i32 -> i1
  %3 = nvvm.mbarrier.try_wait %barrier, %phase {relaxed = true, scope = #nvvm.mem_scope<cluster>} : !llvm.ptr, i32 -> i1
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @mbarrier_try_wait_phase(%arg0: !llvm.ptr, %arg1: i32) {
    %0 = nvvm.mbarrier.try_wait %arg0, %arg1 : !llvm.ptr, i32 -> i1
    %1 = nvvm.mbarrier.try_wait %arg0, %arg1 {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr, i32 -> i1
    %2 = nvvm.mbarrier.try_wait %arg0, %arg1 {relaxed = true} : !llvm.ptr, i32 -> i1
    %3 = nvvm.mbarrier.try_wait %arg0, %arg1 {relaxed = true, scope = #nvvm.mem_scope<cluster>} : !llvm.ptr, i32 -> i1
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32)>, linkage = #llvm.linkage<external>, sym_name = "mbarrier_try_wait_phase", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: i32):
    %0 = "nvvm.mbarrier.try_wait"(%arg0, %arg1) <{relaxed = false, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr, i32) -> i1
    %1 = "nvvm.mbarrier.try_wait"(%arg0, %arg1) <{relaxed = false, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr, i32) -> i1
    %2 = "nvvm.mbarrier.try_wait"(%arg0, %arg1) <{relaxed = true, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr, i32) -> i1
    %3 = "nvvm.mbarrier.try_wait"(%arg0, %arg1) <{relaxed = true, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr, i32) -> i1
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mbarrier_try_wait_cover_0 {
            input: r#"llvm.func @mbarrier_try_wait_phase_with_timelimit(%barrier: !llvm.ptr, %phase : i32, %ticks : i32) {
  %0 = nvvm.mbarrier.try_wait %barrier, %phase, %ticks : !llvm.ptr, i32, i32 -> i1
  %1 = nvvm.mbarrier.try_wait %barrier, %phase, %ticks {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr, i32, i32 -> i1

  %2 = nvvm.mbarrier.try_wait %barrier, %phase, %ticks {relaxed = true} : !llvm.ptr, i32, i32 -> i1
  %3 = nvvm.mbarrier.try_wait %barrier, %phase, %ticks {relaxed = true, scope = #nvvm.mem_scope<cluster>} : !llvm.ptr, i32, i32 -> i1
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @mbarrier_try_wait_phase_with_timelimit(%arg0: !llvm.ptr, %arg1: i32, %arg2: i32) {
    %0 = nvvm.mbarrier.try_wait %arg0, %arg1, %arg2 : !llvm.ptr, i32, i32 -> i1
    %1 = nvvm.mbarrier.try_wait %arg0, %arg1, %arg2 {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr, i32, i32 -> i1
    %2 = nvvm.mbarrier.try_wait %arg0, %arg1, %arg2 {relaxed = true} : !llvm.ptr, i32, i32 -> i1
    %3 = nvvm.mbarrier.try_wait %arg0, %arg1, %arg2 {relaxed = true, scope = #nvvm.mem_scope<cluster>} : !llvm.ptr, i32, i32 -> i1
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "mbarrier_try_wait_phase_with_timelimit", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: i32, %arg2: i32):
    %0 = "nvvm.mbarrier.try_wait"(%arg0, %arg1, %arg2) <{relaxed = false, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr, i32, i32) -> i1
    %1 = "nvvm.mbarrier.try_wait"(%arg0, %arg1, %arg2) <{relaxed = false, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr, i32, i32) -> i1
    %2 = "nvvm.mbarrier.try_wait"(%arg0, %arg1, %arg2) <{relaxed = true, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr, i32, i32) -> i1
    %3 = "nvvm.mbarrier.try_wait"(%arg0, %arg1, %arg2) <{relaxed = true, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr, i32, i32) -> i1
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
