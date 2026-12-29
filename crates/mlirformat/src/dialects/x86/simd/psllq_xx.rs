use super::*;

/// `psllq`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.psllq_xx",
    asmfmt = "psllq $dst:mm1, $src2:mm2",
    mcfmt = "0F F3 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PsllqXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
