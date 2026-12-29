use super::*;

/// `psignw`（寄存器、寄存器）
#[mlir::op(
    "x86.psignw_rr",
    asmfmt = "psignw $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 38 09 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PsignwRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
