#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.mbarrier.arrive_drop`: MBarrier Arrive-Drop Operation
///
/// The `nvvm.mbarrier.arrive_drop` operation decrements the expected arrival
/// count of the *mbarrier object* by `count` and then performs an arrive-on
/// operation. When `count` is not specified, it defaults to 1. The decrement
/// of the expected arrival count applies to all the subsequent phases of the
/// *mbarrier object*. The remaining semantics are identical to those of the
/// `nvvm.mbarrier.arrive` operation.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#parallel-synchronization-and-communication-instructions-mbarrier-arrive-drop)
#[mlir::op(
    "nvvm.mbarrier.arrive_drop",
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
pub struct MBarrierArriveDropOp<'a> {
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
        accept mbarrier_arrive_drop_upstream {
            input: r#"llvm.func @mbarrier_arrive_drop_shared_cluster(%barrier: !llvm.ptr<7>, %count : i32) {
  nvvm.mbarrier.arrive_drop %barrier : !llvm.ptr<7>
  nvvm.mbarrier.arrive_drop %barrier, %count : !llvm.ptr<7>
  nvvm.mbarrier.arrive_drop %barrier, %count {scope = #nvvm.mem_scope<cta>} : !llvm.ptr<7>
  nvvm.mbarrier.arrive_drop %barrier, %count {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<7>

  nvvm.mbarrier.arrive_drop %barrier {relaxed = true} : !llvm.ptr<7>
  nvvm.mbarrier.arrive_drop %barrier, %count {relaxed = true} : !llvm.ptr<7>
  nvvm.mbarrier.arrive_drop %barrier, %count {scope = #nvvm.mem_scope<cta>, relaxed = true} : !llvm.ptr<7>
  nvvm.mbarrier.arrive_drop %barrier, %count {scope = #nvvm.mem_scope<cluster>, relaxed = true} : !llvm.ptr<7>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @mbarrier_arrive_drop_shared_cluster(%arg0: !llvm.ptr<7>, %arg1: i32) {
    nvvm.mbarrier.arrive_drop %arg0 : !llvm.ptr<7>
    nvvm.mbarrier.arrive_drop %arg0, %arg1 : !llvm.ptr<7>
    nvvm.mbarrier.arrive_drop %arg0, %arg1 : !llvm.ptr<7>
    nvvm.mbarrier.arrive_drop %arg0, %arg1 {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<7>
    nvvm.mbarrier.arrive_drop %arg0 {relaxed = true} : !llvm.ptr<7>
    nvvm.mbarrier.arrive_drop %arg0, %arg1 {relaxed = true} : !llvm.ptr<7>
    nvvm.mbarrier.arrive_drop %arg0, %arg1 {relaxed = true} : !llvm.ptr<7>
    nvvm.mbarrier.arrive_drop %arg0, %arg1 {relaxed = true, scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<7>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<7>, i32)>, linkage = #llvm.linkage<external>, sym_name = "mbarrier_arrive_drop_shared_cluster", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<7>, %arg1: i32):
    "nvvm.mbarrier.arrive_drop"(%arg0) <{relaxed = false, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<7>) -> ()
    "nvvm.mbarrier.arrive_drop"(%arg0, %arg1) <{relaxed = false, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<7>, i32) -> ()
    "nvvm.mbarrier.arrive_drop"(%arg0, %arg1) <{relaxed = false, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<7>, i32) -> ()
    "nvvm.mbarrier.arrive_drop"(%arg0, %arg1) <{relaxed = false, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr<7>, i32) -> ()
    "nvvm.mbarrier.arrive_drop"(%arg0) <{relaxed = true, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<7>) -> ()
    "nvvm.mbarrier.arrive_drop"(%arg0, %arg1) <{relaxed = true, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<7>, i32) -> ()
    "nvvm.mbarrier.arrive_drop"(%arg0, %arg1) <{relaxed = true, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<7>, i32) -> ()
    "nvvm.mbarrier.arrive_drop"(%arg0, %arg1) <{relaxed = true, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr<7>, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mbarrier_arrive_drop_cover_0 {
            input: r#"llvm.func @mbarrier_arrive_drop_generic(%barrier: !llvm.ptr, %count : i32) {
  %0 = nvvm.mbarrier.arrive_drop %barrier : !llvm.ptr  -> i64
  %1 = nvvm.mbarrier.arrive_drop %barrier, %count : !llvm.ptr  -> i64
  %2 = nvvm.mbarrier.arrive_drop %barrier, %count {scope = #nvvm.mem_scope<cta>} : !llvm.ptr  -> i64
  %3 = nvvm.mbarrier.arrive_drop %barrier, %count {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr  -> i64

  %4 = nvvm.mbarrier.arrive_drop %barrier {relaxed = true} : !llvm.ptr  -> i64
  %5 = nvvm.mbarrier.arrive_drop %barrier, %count {relaxed = true} : !llvm.ptr  -> i64
  %6 = nvvm.mbarrier.arrive_drop %barrier, %count {scope = #nvvm.mem_scope<cta>, relaxed = true} : !llvm.ptr  -> i64
  %7 = nvvm.mbarrier.arrive_drop %barrier, %count {scope = #nvvm.mem_scope<cluster>, relaxed = true} : !llvm.ptr  -> i64
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @mbarrier_arrive_drop_generic(%arg0: !llvm.ptr, %arg1: i32) {
    %0 = nvvm.mbarrier.arrive_drop %arg0 : !llvm.ptr -> i64
    %1 = nvvm.mbarrier.arrive_drop %arg0, %arg1 : !llvm.ptr -> i64
    %2 = nvvm.mbarrier.arrive_drop %arg0, %arg1 : !llvm.ptr -> i64
    %3 = nvvm.mbarrier.arrive_drop %arg0, %arg1 {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr -> i64
    %4 = nvvm.mbarrier.arrive_drop %arg0 {relaxed = true} : !llvm.ptr -> i64
    %5 = nvvm.mbarrier.arrive_drop %arg0, %arg1 {relaxed = true} : !llvm.ptr -> i64
    %6 = nvvm.mbarrier.arrive_drop %arg0, %arg1 {relaxed = true} : !llvm.ptr -> i64
    %7 = nvvm.mbarrier.arrive_drop %arg0, %arg1 {relaxed = true, scope = #nvvm.mem_scope<cluster>} : !llvm.ptr -> i64
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32)>, linkage = #llvm.linkage<external>, sym_name = "mbarrier_arrive_drop_generic", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: i32):
    %0 = "nvvm.mbarrier.arrive_drop"(%arg0) <{relaxed = false, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr) -> i64
    %1 = "nvvm.mbarrier.arrive_drop"(%arg0, %arg1) <{relaxed = false, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr, i32) -> i64
    %2 = "nvvm.mbarrier.arrive_drop"(%arg0, %arg1) <{relaxed = false, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr, i32) -> i64
    %3 = "nvvm.mbarrier.arrive_drop"(%arg0, %arg1) <{relaxed = false, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr, i32) -> i64
    %4 = "nvvm.mbarrier.arrive_drop"(%arg0) <{relaxed = true, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr) -> i64
    %5 = "nvvm.mbarrier.arrive_drop"(%arg0, %arg1) <{relaxed = true, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr, i32) -> i64
    %6 = "nvvm.mbarrier.arrive_drop"(%arg0, %arg1) <{relaxed = true, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr, i32) -> i64
    %7 = "nvvm.mbarrier.arrive_drop"(%arg0, %arg1) <{relaxed = true, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr, i32) -> i64
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
