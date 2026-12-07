use super::*;

#[mlir::op(
    "llvm.intr.vp.reduce.fadd",
    generic_only,
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct VPReduceFAddOp {
    pub satrt_value: ValueId,
    pub val: ValueId,
    pub mask: ValueId,
    #[dtype(is = i32)]
    pub evl: ValueId,
    pub res: Type<'static>,
}
