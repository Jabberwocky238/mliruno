use super::*;

/// `pcmpgtb`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.pcmpgtb_xx",
    asmfmt = "pcmpgtb $dst:mm1, $src2:mm2",
    mcfmt = "0F 64 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PcmpgtbXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
