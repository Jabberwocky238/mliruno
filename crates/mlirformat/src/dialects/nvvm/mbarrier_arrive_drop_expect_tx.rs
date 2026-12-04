#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.mbarrier.arrive_drop.expect_tx`: MBarrier arrive_drop with expected transaction count
///
/// The `nvvm.mbarrier.arrive_drop.expect_tx` operation is similar to the
/// `nvvm.mbarrier.arrive.expect_tx` operation except that it performs an
/// `arrive_drop` operation instead of only an `arrive` operation.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#parallel-synchronization-and-communication-instructions-mbarrier-arrive-drop)
#[mlir::op("nvvm.mbarrier.arrive_drop.expect_tx", format = "$addr `,` $txcount attr-dict `:` qualified(type($addr)) `,` qualified(type($txcount)) (`->` type($res)^)?", results(res), ods("scope" = C::DialectCases("nvvm.mem_scope", Pick::OneOf(&["cta", "cluster", "gpu", "sys"])), "relaxed" = C::Bool), kinds(operands = [K::Any, K::Integer]))]
pub struct MBarrierArriveDropExpectTxOp<'a> {
    #[slot(addr_ty)]
    pub addr: ValueId,
    #[slot(txcount_ty)]
    pub txcount: ValueId,
    #[attr(dialect = "nvvm.mem_scope", default = "<cta>")]
    pub scope: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub relaxed: Option<Attribute<'a>>,
    pub addr_ty: Type<'a>,
    #[dtype(is = i32)]
    pub txcount_ty: Type<'a>,
    #[dtype(is = i64)]
    pub res: Vec<Type<'a>>,
}
