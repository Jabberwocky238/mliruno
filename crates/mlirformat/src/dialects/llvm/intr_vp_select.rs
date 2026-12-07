use super::*;

#[mlir::op(
    "llvm.intr.vp.select",
    generic_only,
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct VPSelectMinOp {
    pub cond: ValueId,
    pub true_val: ValueId,
    pub false_val: ValueId,
    #[dtype(is = i32)]
    pub evl: ValueId,
    pub res: Type<'static>,
}
