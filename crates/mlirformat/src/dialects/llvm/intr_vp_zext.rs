use super::*;

#[mlir::op(
    "llvm.intr.vp.zext",
    generic_only,
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct VPZExtOp {
    pub src: ValueId,
    pub mask: ValueId,
    #[dtype(is = i32)]
    pub evl: ValueId,
    pub res: Type<'static>,
}
