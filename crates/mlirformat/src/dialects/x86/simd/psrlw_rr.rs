use super::*;

/// `psrlw`（寄存器、寄存器）
#[mlir::op(
    "x86.psrlw_rr",
    asmfmt = "psrlw $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F D1 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PsrlwRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
