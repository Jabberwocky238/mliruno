use super::*;

#[mlir::op(
    "llvm.intr.vp.fma",
    generic_only,
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct VPFmaOp {
    pub op1: ValueId,
    pub op2: ValueId,
    pub op3: ValueId,
    pub mask: ValueId,
    #[dtype(is = i32)]
    pub evl: ValueId,
    pub res: Type<'static>,
}
