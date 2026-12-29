use super::*;

/// `pmovzxwd`（寄存器、寄存器）
#[mlir::op(
    "x86.pmovzxwd_rr",
    asmfmt = "pmovzxwd $dst:xmm1, $src1:xmm2",
    mcfmt = "66 0F 38 33 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct PmovzxwdRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
