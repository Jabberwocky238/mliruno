use super::*;

/// `psubd`（寄存器、寄存器）
#[mlir::op(
    "x86.psubd_rr",
    asmfmt = "psubd $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F FA /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PsubdRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
