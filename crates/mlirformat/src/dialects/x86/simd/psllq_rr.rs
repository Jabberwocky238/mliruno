use super::*;

/// `psllq`（寄存器、寄存器）
#[mlir::op(
    "x86.psllq_rr",
    asmfmt = "psllq $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F F3 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PsllqRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
