use super::*;

/// MBarrier Initialization Op
#[mlir::op(
    "nvvm.mbarrier.init",
    format = "$addr `,` $count (`,` `predicate` `=` $predicate^)? attr-dict `:` type(operands)",
    traits(AnyTypeOf<(LLVM_PointerInAddressSpace<0>, LLVM_PointerInAddressSpace<3>)>(addr), I32(count), I1(predicate))
)]
pub struct MBarrierInitOp {
    pub addr: ValueId,
    pub count: ValueId,
    pub predicate: Option<ValueId>,
}
