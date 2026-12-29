use super::*;

/// `pabsd`（寄存器、寄存器）
#[mlir::op(
    "x86.pabsd_rr",
    asmfmt = "pabsd $dst:xmm1, $src1:xmm2",
    mcfmt = "66 0F 38 1E /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct PabsdRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
