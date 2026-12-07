use super::*;

#[mlir::op(
    "llvm.intr.vscale",
    generic_only
)]
pub struct vscale {
    pub res: Type<'static>,
}
