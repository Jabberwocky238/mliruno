use super::*;

#[mlir::op(
    "llvm.intr.vp.trunc",
    generic_only,
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct VPTruncOp {
    pub src: ValueId,
    pub mask: ValueId,
    #[dtype(is = i32)]
    pub evl: ValueId,
    pub res: Type<'static>,
}
