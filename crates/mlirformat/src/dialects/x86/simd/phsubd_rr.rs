use super::*;

/// `phsubd`（寄存器、寄存器）
#[mlir::op(
    "x86.phsubd_rr",
    asmfmt = "phsubd $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 38 06 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PhsubdRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
