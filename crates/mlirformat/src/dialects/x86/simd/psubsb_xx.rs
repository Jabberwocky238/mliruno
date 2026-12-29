use super::*;

/// `psubsb`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.psubsb_xx",
    asmfmt = "psubsb $dst:mm1, $src2:mm2",
    mcfmt = "0F E8 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PsubsbXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
