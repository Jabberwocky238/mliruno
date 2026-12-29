use super::*;

/// `pmovsxbd`（寄存器、寄存器）
#[mlir::op(
    "x86.pmovsxbd_rr",
    asmfmt = "pmovsxbd $dst:xmm1, $src1:xmm2",
    mcfmt = "66 0F 38 21 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct PmovsxbdRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
