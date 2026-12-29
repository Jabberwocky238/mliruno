use super::*;

/// `psrld`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.psrld_xx",
    asmfmt = "psrld $dst:mm1, $src2:mm2",
    mcfmt = "0F D2 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PsrldXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
