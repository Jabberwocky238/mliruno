use super::*;

#[mlir::op(
    "llvm.intr.vscale",
    generic_only,
    traits(LLVM_Type(res))
)]
pub struct VScaleOp {
    pub res: Type<'static>,
}
