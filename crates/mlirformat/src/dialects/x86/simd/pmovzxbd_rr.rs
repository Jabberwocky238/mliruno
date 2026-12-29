use super::*;

/// `pmovzxbd`（寄存器、寄存器）
#[mlir::op(
    "x86.pmovzxbd_rr",
    asmfmt = "pmovzxbd $dst:xmm1, $src1:xmm2",
    mcfmt = "66 0F 38 31 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct PmovzxbdRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
