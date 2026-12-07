use super::*;

#[mlir::op(
    "llvm.intr.vp.umax",
    generic_only,
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct VPUMaxOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub mask: ValueId,
    #[dtype(is = i32)]
    pub evl: ValueId,
    pub res: Type<'static>,
}
