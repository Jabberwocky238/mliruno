use super::*;

/// `paddusb`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.paddusb_xx",
    asmfmt = "paddusb $dst:mm1, $src2:mm2",
    mcfmt = "0F DC /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PaddusbXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
