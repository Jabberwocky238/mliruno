use super::*;

/// `psrld`（寄存器、寄存器）
#[mlir::op(
    "x86.psrld_rr",
    asmfmt = "psrld $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F D2 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PsrldRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
