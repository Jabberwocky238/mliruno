use super::*;

/// `pcmpeqd`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.pcmpeqd_xx",
    asmfmt = "pcmpeqd $dst:mm1, $src2:mm2",
    mcfmt = "0F 76 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PcmpeqdXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
