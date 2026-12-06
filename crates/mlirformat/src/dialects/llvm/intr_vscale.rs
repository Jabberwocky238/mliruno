use super::*;

#[mlir::op(
    "llvm.intr.vscale", generic_only,
    results(res)
)]
pub struct vscale {
    pub res: Type<'static>,
}
