use super::*;

/// `psignd`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.psignd_xx",
    asmfmt = "psignd $dst:mm1, $src2:mm2",
    mcfmt = "0F 38 0A /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PsigndXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
