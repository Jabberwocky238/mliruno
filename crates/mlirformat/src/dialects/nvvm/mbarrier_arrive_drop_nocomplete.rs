#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.mbarrier.arrive_drop.nocomplete`: MBarrier Arrive-Drop No-Complete Operation
///
/// The `nvvm.mbarrier.arrive_drop.nocomplete` operation decrements the expected
/// arrival count of the *mbarrier object* by the amount `count` and then performs
/// an arrive-on operation on the *mbarrier object* with the guarantee that it
/// will not cause the barrier to complete its current phase.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#parallel-synchronization-and-communication-instructions-mbarrier-arrive-drop)
#[mlir::op("nvvm.mbarrier.arrive_drop.nocomplete", format = "$addr `,` $count attr-dict `:` qualified(type($addr)) `,` qualified(type($count)) `->` type($res)", results(res), kinds(operands = [K::Any, K::Integer], results = [K::Integer]))]
pub struct MBarrierArriveDropNocompleteOp<'a> {
    #[slot(addr_ty)]
    pub addr: ValueId,
    #[slot(count_ty)]
    pub count: ValueId,
    pub addr_ty: Type<'a>,
    #[dtype(is = i32)]
    pub count_ty: Type<'a>,
    #[dtype(is = i64)]
    pub res: Type<'a>,
}
