use super::*;

/// `psllw`（寄存器、寄存器）
#[mlir::op(
    "x86.psllw_rr",
    asmfmt = "psllw $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F F1 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PsllwRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
