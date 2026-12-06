use super::*;

#[mlir::op(
    "llvm.intr.is.constant", generic_only,
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct IsConstantOp {
    #[slot(val_ty)]
    pub val: ValueId,
    pub val_ty: Type<'static>,
    #[dtype(is = i1)]
    pub res: Type<'static>,
}
