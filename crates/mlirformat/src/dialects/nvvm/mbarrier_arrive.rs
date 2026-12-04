#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.mbarrier.arrive`: MBarrier Arrive Operation
///
/// The `nvvm.mbarrier.arrive` operation performs an arrive-on operation on the
/// *mbarrier object* at the specified address. Uses the default `.release.cta` semantics.
/// This release pattern establishes memory ordering for operations occurring in program
/// order before this arrive instruction by making operations from the current thread
/// visible to subsequent operations in other threads within the CTA. When other threads
/// perform corresponding acquire operations (like 'mbarrier.test.wait'), they synchronize
/// with this release pattern.
///
/// This operation causes the executing thread to signal its arrival at the barrier.
///
/// - `res`: When the `space` is not shared_cluster, this operation returns an
///   opaque 64-bit value capturing the phase of the *mbarrier object* prior to
///   the arrive-on operation. The contents of this return value are
///   implementation-specific. An *mbarrier object* located in the shared_cluster
///   space cannot return a value.
///
/// The operation takes the following operands:
/// - `addr`: A pointer to the memory location of the *mbarrier object*. The `addr`
///   must be a pointer to generic or shared_cta or shared_cluster memory. When it
///   is generic, the underlying address must be within the shared_cta memory space;
///   otherwise the behavior is undefined.
/// - `count`: This specifies the amount by which the pending arrival count is
///   decremented. If the `count` argument is not specified, the pending arrival
///   count is decremented by 1.
/// - `scope`: This specifies the set of threads that directly observe the memory
///   synchronizing effect of the `mbarrier.arrive` operation.
/// - `space`: This indicates the memory space where the mbarrier object resides.
/// - `relaxed`: When set to true, the `arrive` operation has relaxed memory semantics
///   and does not provide any ordering or visibility guarantees.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#parallel-synchronization-and-communication-instructions-mbarrier-arrive)
#[mlir::op(
    "nvvm.mbarrier.arrive",
    format = "$addr (`,` $count^)? attr-dict `:` type($addr) (`->` type($res)^)?",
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
    types(
        "addr" = Tp::Or(&[
            Tp::And(&[
                Tp::Dialect("llvm.ptr"),
                Tp::AddressSpace(0)
            ]),
            Tp::And(&[
                Tp::Dialect("llvm.ptr"),
                Tp::AddressSpace(3)
            ]),
            Tp::And(&[
                Tp::Dialect("llvm.ptr"),
                Tp::AddressSpace(7)
            ])
        ]),
        "count" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "res" = Tp::Int(
            Some(64),
            Some(Sign::Signless)
        )
    )
)]
pub struct MBarrierArriveOp<'a> {
    #[slot(addr_ty)]
    pub addr: ValueId,
    #[slot(count_ty)]
    pub count: Vec<ValueId>,
    #[attr(dialect = "nvvm.mem_scope", default = "<cta>")]
    pub scope: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub relaxed: Option<Attribute<'a>>,
    pub addr_ty: Type<'a>,
    #[dtype(is = i32)]
    pub count_ty: Type<'a>,
    #[dtype(is = i64)]
    pub res: Vec<Type<'a>>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept mbarrier_arrive_upstream {
            input: r#"llvm.func private @mbarrier_arrive(%barrier: !llvm.ptr) {
  %0 = nvvm.mbarrier.arrive %barrier : !llvm.ptr  -> i64
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func private @mbarrier_arrive(%arg0: !llvm.ptr) {
    %0 = nvvm.mbarrier.arrive %arg0 : !llvm.ptr -> i64
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<private>, sym_name = "mbarrier_arrive", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "nvvm.mbarrier.arrive"(%arg0) <{relaxed = false, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr) -> i64
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mbarrier_arrive_cover_0 {
            input: r#"llvm.func @mbarrier_arrive_ignore_retval(%count : i32, %barrier: !llvm.ptr<3>) {
  // Result silently discarded (backward compatible form)
  nvvm.mbarrier.arrive %barrier, %count : !llvm.ptr<3>
  // Result explicitly captured
  %0 = nvvm.mbarrier.arrive %barrier, %count : !llvm.ptr<3> -> i64

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @mbarrier_arrive_ignore_retval(%arg0: i32, %arg1: !llvm.ptr<3>) {
    nvvm.mbarrier.arrive %arg1, %arg0 : !llvm.ptr<3>
    %0 = nvvm.mbarrier.arrive %arg1, %arg0 : !llvm.ptr<3> -> i64
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, ptr<3>)>, linkage = #llvm.linkage<external>, sym_name = "mbarrier_arrive_ignore_retval", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: !llvm.ptr<3>):
    "nvvm.mbarrier.arrive"(%arg1, %arg0) <{relaxed = false, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<3>, i32) -> ()
    %0 = "nvvm.mbarrier.arrive"(%arg1, %arg0) <{relaxed = false, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<3>, i32) -> i64
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
