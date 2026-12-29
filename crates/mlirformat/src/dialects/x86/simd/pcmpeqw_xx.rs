use super::*;

/// `pcmpeqw`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.pcmpeqw_xx",
    asmfmt = "pcmpeqw $dst:mm1, $src2:mm2",
    mcfmt = "0F 75 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PcmpeqwXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
