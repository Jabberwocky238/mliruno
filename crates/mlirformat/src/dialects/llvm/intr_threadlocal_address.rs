use super::*;

#[mlir::op(
    "llvm.intr.threadlocal.address", generic_only,
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct ThreadlocalAddressOp {
    #[slot(global_ty)]
    pub global: ValueId,
    pub global_ty: Type<'static>,
    pub res: Type<'static>,
}
