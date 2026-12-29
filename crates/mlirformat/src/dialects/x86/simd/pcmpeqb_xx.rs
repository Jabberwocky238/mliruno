use super::*;

/// `pcmpeqb`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.pcmpeqb_xx",
    asmfmt = "pcmpeqb $dst:mm1, $src2:mm2",
    mcfmt = "0F 74 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PcmpeqbXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
