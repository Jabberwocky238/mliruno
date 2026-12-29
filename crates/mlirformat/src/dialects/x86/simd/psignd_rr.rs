use super::*;

/// `psignd`（寄存器、寄存器）
#[mlir::op(
    "x86.psignd_rr",
    asmfmt = "psignd $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 38 0A /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PsigndRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
