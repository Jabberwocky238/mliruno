use super::*;

/// `psrlw`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.psrlw_xx",
    asmfmt = "psrlw $dst:mm1, $src2:mm2",
    mcfmt = "0F D1 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PsrlwXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
