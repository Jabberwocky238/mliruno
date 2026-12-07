use super::*;

#[mlir::op(
    "llvm.intr.vp.fsub",
    generic_only,
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct VPFSubOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub mask: ValueId,
    #[dtype(is = i32)]
    pub evl: ValueId,
    pub res: Type<'static>,
}
