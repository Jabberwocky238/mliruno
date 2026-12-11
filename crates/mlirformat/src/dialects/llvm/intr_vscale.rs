use super::*;

#[mlir::op(
    "llvm.intr.vscale",
    generic_only
)]
pub struct VScaleOp {
    pub res: Type<'static>,
}
