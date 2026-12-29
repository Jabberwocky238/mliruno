use super::*;

/// `psignb`（寄存器、寄存器）
#[mlir::op(
    "x86.psignb_rr",
    asmfmt = "psignb $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 38 08 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PsignbRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
