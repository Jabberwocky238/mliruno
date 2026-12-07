use super::*;

#[mlir::op(
    "llvm.intr.is.constant",
    generic_only,
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct IsConstantOp {
    pub val: ValueId,
    #[dtype(is = i1)]
    pub res: Type<'static>,
}
