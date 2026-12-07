use super::*;

#[mlir::op(
    "llvm.intr.vp.reduce.fmax",
    generic_only,
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct VPReduceFMaxOp {
    pub satrt_value: ValueId,
    pub val: ValueId,
    pub mask: ValueId,
    #[dtype(is = i32)]
    pub evl: ValueId,
    pub res: Type<'static>,
}
