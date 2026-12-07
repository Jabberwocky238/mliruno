use super::*;

#[mlir::op(
    "llvm.intr.threadlocal.address",
    generic_only,
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct ThreadlocalAddressOp {
    pub global: ValueId,
    pub res: Type<'static>,
}
