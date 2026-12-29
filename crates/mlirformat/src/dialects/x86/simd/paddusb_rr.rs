use super::*;

/// `paddusb`（寄存器、寄存器）
#[mlir::op(
    "x86.paddusb_rr",
    asmfmt = "paddusb $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F DC /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PaddusbRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
