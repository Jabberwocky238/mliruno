use super::*;

/// `psubusb`（寄存器、寄存器）
#[mlir::op(
    "x86.psubusb_rr",
    asmfmt = "psubusb $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F D8 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PsubusbRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
