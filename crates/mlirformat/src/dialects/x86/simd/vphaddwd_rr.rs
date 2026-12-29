use super::*;

/// `vphaddwd`（寄存器、寄存器）
#[mlir::op(
    "x86.vphaddwd_rr",
    asmfmt = "vphaddwd $dst:xmm1, $src1:xmm2",
    mcfmt = "XOP.128.09.W0 C6 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct VphaddwdRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
