#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.mbarrier.arrive.expect_tx`: MBarrier Arrive with Expected Transaction Count
///
/// The `nvvm.mbarrier.arrive.expect_tx` operation performs an expect-tx operation
/// followed by an arrive-on operation on the *mbarrier object*. Uses the default
/// `.release.cta` semantics. This release pattern establishes memory ordering for
/// operations occurring in program order before this arrive instruction by making
/// operations from the current thread visible to subsequent operations in other
/// threads within the CTA. When other threads perform corresponding acquire operations
/// (like 'mbarrier.test.wait'), they synchronize with this release pattern.
///
/// This operation first performs an expect-tx operation with the specified transaction
/// count, then performs an arrive-on operation with an implicit count of 1. The
/// expect-tx operation increases the expect-count of the *mbarrier object* by the
/// specified value (i.e. `txcount`), setting the current phase to expect and track
/// the completion of additional asynchronous transactions.
///
/// The operation takes the following operands:
/// - `addr`: A pointer to the memory location of the *mbarrier object*. Uses generic
///   addressing, but the address must still be in the shared memory space.
/// - `txcount`: An unsigned integer specifying the expected transaction count
///   for the expect-tx operation. This represents the number of asynchronous transactions
///   expected to complete before the barrier phase completes.
/// - `scope`: This specifies the set of threads that directly observe the memory
///   synchronizing effect of the `mbarrier.test.wait` operation.
/// - `relaxed`: When set to true, the `arrive` operation has relaxed memory semantics
///   and does not provide any ordering or visibility guarantees.
/// - `predicate`: Optional predicate for conditional execution used only when lowering to
///   inline-ptx.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#parallel-synchronization-and-communication-instructions-mbarrier-arrive-drop)
#[mlir::op(
    "nvvm.mbarrier.arrive.expect_tx",
    format = "$addr `,` $txcount (`,` `predicate` `=` $predicate^)? attr-dict `:` type($addr, $txcount, $predicate) (`->` type($res)^)?",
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
        "txcount" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "predicate" = Tp::Int(
            Some(1),
            Some(Sign::Signless)
        ),
        "res" = Tp::Int(
            Some(64),
            Some(Sign::Signless)
        )
    )
)]
pub struct MBarrierArriveExpectTxOp<'a> {
    #[slot(addr_ty)]
    pub addr: ValueId,
    #[slot(txcount_ty)]
    pub txcount: ValueId,
    #[slot(predicate_ty)]
    pub predicate: Vec<ValueId>,
    #[attr(dialect = "nvvm.mem_scope", default = "<cta>")]
    pub scope: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub relaxed: Option<Attribute<'a>>,
    pub addr_ty: Type<'a>,
    #[dtype(is = i32)]
    pub txcount_ty: Type<'a>,
    #[dtype(is = i1)]
    pub predicate_ty: Type<'a>,
    #[dtype(is = i64)]
    pub res: Vec<Type<'a>>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept mbarrier_arrive_expect_tx_upstream {
            input: r#"llvm.func @init_mbarrier_arrive_expect_tx(%barrier : !llvm.ptr<3>, %txcount : i32, %pred : i1) {
  nvvm.mbarrier.arrive.expect_tx %barrier, %txcount, predicate = %pred : !llvm.ptr<3>, i32, i1 
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @init_mbarrier_arrive_expect_tx(%arg0: !llvm.ptr<3>, %arg1: i32, %arg2: i1) {
    nvvm.mbarrier.arrive.expect_tx %arg0, %arg1, predicate = %arg2 : !llvm.ptr<3>, i32, i1
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<3>, i32, i1)>, linkage = #llvm.linkage<external>, sym_name = "init_mbarrier_arrive_expect_tx", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<3>, %arg1: i32, %arg2: i1):
    "nvvm.mbarrier.arrive.expect_tx"(%arg0, %arg1, %arg2) <{relaxed = false, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<3>, i32, i1) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mbarrier_arrive_expect_tx_cover_0 {
            input: r#"llvm.func @mbarrier_arrive_expect_tx_shared_cluster(%barrier: !llvm.ptr<7>, %txcount : i32) {
  nvvm.mbarrier.arrive.expect_tx %barrier, %txcount : !llvm.ptr<7>, i32
  nvvm.mbarrier.arrive.expect_tx %barrier, %txcount {scope = #nvvm.mem_scope<cta>} : !llvm.ptr<7>, i32
  nvvm.mbarrier.arrive.expect_tx %barrier, %txcount {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<7>, i32

  nvvm.mbarrier.arrive.expect_tx %barrier, %txcount {relaxed = true} : !llvm.ptr<7>, i32
  nvvm.mbarrier.arrive.expect_tx %barrier, %txcount {scope = #nvvm.mem_scope<cta>, relaxed = true} : !llvm.ptr<7>, i32
  nvvm.mbarrier.arrive.expect_tx %barrier, %txcount {scope = #nvvm.mem_scope<cluster>, relaxed = true} : !llvm.ptr<7>, i32
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @mbarrier_arrive_expect_tx_shared_cluster(%arg0: !llvm.ptr<7>, %arg1: i32) {
    nvvm.mbarrier.arrive.expect_tx %arg0, %arg1 : !llvm.ptr<7>, i32
    nvvm.mbarrier.arrive.expect_tx %arg0, %arg1 : !llvm.ptr<7>, i32
    nvvm.mbarrier.arrive.expect_tx %arg0, %arg1 {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<7>, i32
    nvvm.mbarrier.arrive.expect_tx %arg0, %arg1 {relaxed = true} : !llvm.ptr<7>, i32
    nvvm.mbarrier.arrive.expect_tx %arg0, %arg1 {relaxed = true} : !llvm.ptr<7>, i32
    nvvm.mbarrier.arrive.expect_tx %arg0, %arg1 {relaxed = true, scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<7>, i32
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<7>, i32)>, linkage = #llvm.linkage<external>, sym_name = "mbarrier_arrive_expect_tx_shared_cluster", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<7>, %arg1: i32):
    "nvvm.mbarrier.arrive.expect_tx"(%arg0, %arg1) <{relaxed = false, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<7>, i32) -> ()
    "nvvm.mbarrier.arrive.expect_tx"(%arg0, %arg1) <{relaxed = false, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<7>, i32) -> ()
    "nvvm.mbarrier.arrive.expect_tx"(%arg0, %arg1) <{relaxed = false, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr<7>, i32) -> ()
    "nvvm.mbarrier.arrive.expect_tx"(%arg0, %arg1) <{relaxed = true, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<7>, i32) -> ()
    "nvvm.mbarrier.arrive.expect_tx"(%arg0, %arg1) <{relaxed = true, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<7>, i32) -> ()
    "nvvm.mbarrier.arrive.expect_tx"(%arg0, %arg1) <{relaxed = true, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr<7>, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mbarrier_arrive_expect_tx_cover_1 {
            input: r#"llvm.func @mbarrier_arrive_expect_tx_generic(%barrier: !llvm.ptr, %txcount : i32) {
  %0 = nvvm.mbarrier.arrive.expect_tx %barrier, %txcount : !llvm.ptr, i32 -> i64
  %1 = nvvm.mbarrier.arrive.expect_tx %barrier, %txcount {scope = #nvvm.mem_scope<cta>} : !llvm.ptr, i32 -> i64
  %2 = nvvm.mbarrier.arrive.expect_tx %barrier, %txcount {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr, i32 -> i64

  %3 = nvvm.mbarrier.arrive.expect_tx %barrier, %txcount {relaxed = true} : !llvm.ptr, i32 -> i64
  %4 = nvvm.mbarrier.arrive.expect_tx %barrier, %txcount {scope = #nvvm.mem_scope<cta>, relaxed = true} : !llvm.ptr, i32 -> i64
  %5 = nvvm.mbarrier.arrive.expect_tx %barrier, %txcount {scope = #nvvm.mem_scope<cluster>, relaxed = true} : !llvm.ptr, i32 -> i64
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @mbarrier_arrive_expect_tx_generic(%arg0: !llvm.ptr, %arg1: i32) {
    %0 = nvvm.mbarrier.arrive.expect_tx %arg0, %arg1 : !llvm.ptr, i32 -> i64
    %1 = nvvm.mbarrier.arrive.expect_tx %arg0, %arg1 : !llvm.ptr, i32 -> i64
    %2 = nvvm.mbarrier.arrive.expect_tx %arg0, %arg1 {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr, i32 -> i64
    %3 = nvvm.mbarrier.arrive.expect_tx %arg0, %arg1 {relaxed = true} : !llvm.ptr, i32 -> i64
    %4 = nvvm.mbarrier.arrive.expect_tx %arg0, %arg1 {relaxed = true} : !llvm.ptr, i32 -> i64
    %5 = nvvm.mbarrier.arrive.expect_tx %arg0, %arg1 {relaxed = true, scope = #nvvm.mem_scope<cluster>} : !llvm.ptr, i32 -> i64
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32)>, linkage = #llvm.linkage<external>, sym_name = "mbarrier_arrive_expect_tx_generic", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: i32):
    %0 = "nvvm.mbarrier.arrive.expect_tx"(%arg0, %arg1) <{relaxed = false, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr, i32) -> i64
    %1 = "nvvm.mbarrier.arrive.expect_tx"(%arg0, %arg1) <{relaxed = false, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr, i32) -> i64
    %2 = "nvvm.mbarrier.arrive.expect_tx"(%arg0, %arg1) <{relaxed = false, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr, i32) -> i64
    %3 = "nvvm.mbarrier.arrive.expect_tx"(%arg0, %arg1) <{relaxed = true, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr, i32) -> i64
    %4 = "nvvm.mbarrier.arrive.expect_tx"(%arg0, %arg1) <{relaxed = true, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr, i32) -> i64
    %5 = "nvvm.mbarrier.arrive.expect_tx"(%arg0, %arg1) <{relaxed = true, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr, i32) -> i64
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
