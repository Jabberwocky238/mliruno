use super::*;

#[mlir::op(
    "llvm.intr.vp.reduce.umin",
    generic_only,
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct VPReduceUMinOp {
    pub satrt_value: ValueId,
    pub val: ValueId,
    pub mask: ValueId,
    #[dtype(is = i32)]
    pub evl: ValueId,
    pub res: Type<'static>,
}
