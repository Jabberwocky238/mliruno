use super::*;

#[mlir::op(
    "llvm.intr.vp.load",
    generic_only
)]
pub struct VPLoadOp {
    pub ptr: ValueId,
    pub mask: ValueId,
    #[dtype(is = i32)]
    pub evl: ValueId,
    pub res: Type<'static>,
}
