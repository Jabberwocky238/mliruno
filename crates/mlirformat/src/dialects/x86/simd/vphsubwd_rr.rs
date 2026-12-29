use super::*;

/// `vphsubwd`（寄存器、寄存器）
#[mlir::op(
    "x86.vphsubwd_rr",
    asmfmt = "vphsubwd $dst:xmm1, $src1:xmm2",
    mcfmt = "XOP.128.09.W0 E2 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct VphsubwdRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
