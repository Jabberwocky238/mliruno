use super::*;

#[mlir::op(
    "llvm.intr.is.constant",
    generic_only,
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, LLVM_Type(val), I1(res))
)]
pub struct IsConstantOp {
    pub val: ValueId,
    #[dtype(is = i1)]
    pub res: Type<'static>,
}
