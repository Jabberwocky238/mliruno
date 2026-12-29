use super::*;

/// `psubusb`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.psubusb_xx",
    asmfmt = "psubusb $dst:mm1, $src2:mm2",
    mcfmt = "0F D8 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PsubusbXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
