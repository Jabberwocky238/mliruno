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
#[mlir::op("nvvm.mbarrier.arrive_drop", format = "$addr (`,` $count^)? attr-dict `:` type($addr) (`->` type($res)^)?", results(res), ods("scope" = C::DialectCases("nvvm.mem_scope", Pick::OneOf(&["cta", "cluster", "gpu", "sys"])), "relaxed" = C::Bool))]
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
