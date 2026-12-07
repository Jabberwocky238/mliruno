use super::*;

#[mlir::op(
    "llvm.intr.vp.fptosi",
    generic_only,
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct VPFPToSIOp {
    pub src: ValueId,
    pub mask: ValueId,
    #[dtype(is = i32)]
    pub evl: ValueId,
    pub res: Type<'static>,
}
