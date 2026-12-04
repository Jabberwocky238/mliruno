#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.mbarrier.complete_tx`: MBarrier complete-tx Operation
///
/// The `nvvm.mbarrier.complete_tx` operation decrements the transaction
/// count of the *mbarrier object* at `addr` by `txcount`. It also signals
/// the completion of asynchronous transactions that were tracked by the
/// current phase. The `scope` specifies the set of threads that can directly
/// observe the memory synchronizing effect of the `mbarrier.complete_tx`
/// operation. `CTA` and `CLUSTER` are the only allowed values for `scope`.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#parallel-synchronization-and-communication-instructions-mbarrier-complete-tx)
#[mlir::op(
    "nvvm.mbarrier.complete_tx",
    format = "$addr `,` $txcount attr-dict `:` qualified(type($addr)) `,` qualified(type($txcount))",
    ods("scope" = C::DialectCases(
        "nvvm.mem_scope",
        Pick::OneOf(&[
            "cta",
            "cluster",
            "gpu",
            "sys"
        ])
    )),
    kinds(operands = [
        K::Any,
        K::Integer
    ]),
    types(
        "addr" = Tp::Or(&[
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
        )
    )
)]
pub struct MBarrierCompleteTxOp<'a> {
    #[slot(addr_ty)]
    pub addr: ValueId,
    #[slot(txcount_ty)]
    pub txcount: ValueId,
    #[attr(dialect = "nvvm.mem_scope", default = "<cta>")]
    pub scope: Option<Attribute<'a>>,
    pub addr_ty: Type<'a>,
    #[dtype(is = i32)]
    pub txcount_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept mbarrier_complete_tx_accept_0 {
            input: r#"llvm.func @mbarrier_complete_tx_shared(%barrier: !llvm.ptr<3>, %tx_count : i32) {
  nvvm.mbarrier.complete_tx %barrier, %tx_count : !llvm.ptr<3>, i32
  nvvm.mbarrier.complete_tx %barrier, %tx_count {scope = #nvvm.mem_scope<cta>} : !llvm.ptr<3>, i32
  nvvm.mbarrier.complete_tx %barrier, %tx_count {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<3>, i32

  llvm.return
}

llvm.func @mbarrier_complete_tx_shared_cluster(%barrier: !llvm.ptr<7>, %tx_count : i32) {
  nvvm.mbarrier.complete_tx %barrier, %tx_count : !llvm.ptr<7>, i32
  nvvm.mbarrier.complete_tx %barrier, %tx_count {scope = #nvvm.mem_scope<cta>} : !llvm.ptr<7>, i32
  nvvm.mbarrier.complete_tx %barrier, %tx_count {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<7>, i32

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @mbarrier_complete_tx_shared(%arg0: !llvm.ptr<3>, %arg1: i32) {
    nvvm.mbarrier.complete_tx %arg0, %arg1 : !llvm.ptr<3>, i32
    nvvm.mbarrier.complete_tx %arg0, %arg1 : !llvm.ptr<3>, i32
    nvvm.mbarrier.complete_tx %arg0, %arg1 {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<3>, i32
    llvm.return
  }
  llvm.func @mbarrier_complete_tx_shared_cluster(%arg0: !llvm.ptr<7>, %arg1: i32) {
    nvvm.mbarrier.complete_tx %arg0, %arg1 : !llvm.ptr<7>, i32
    nvvm.mbarrier.complete_tx %arg0, %arg1 : !llvm.ptr<7>, i32
    nvvm.mbarrier.complete_tx %arg0, %arg1 {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<7>, i32
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<3>, i32)>, linkage = #llvm.linkage<external>, sym_name = "mbarrier_complete_tx_shared", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: !llvm.ptr<3>, %arg3: i32):
    "nvvm.mbarrier.complete_tx"(%arg2, %arg3) <{scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<3>, i32) -> ()
    "nvvm.mbarrier.complete_tx"(%arg2, %arg3) <{scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<3>, i32) -> ()
    "nvvm.mbarrier.complete_tx"(%arg2, %arg3) <{scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr<3>, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<7>, i32)>, linkage = #llvm.linkage<external>, sym_name = "mbarrier_complete_tx_shared_cluster", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<7>, %arg1: i32):
    "nvvm.mbarrier.complete_tx"(%arg0, %arg1) <{scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<7>, i32) -> ()
    "nvvm.mbarrier.complete_tx"(%arg0, %arg1) <{scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<7>, i32) -> ()
    "nvvm.mbarrier.complete_tx"(%arg0, %arg1) <{scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr<7>, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
