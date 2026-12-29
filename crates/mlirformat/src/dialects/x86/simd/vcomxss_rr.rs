use super::*;

/// `vcomxss`（寄存器、寄存器）
#[mlir::op(
    "x86.vcomxss_rr",
    asmfmt = "vcomxss $src1:xmm1, $src2:xmm2 {sae}",
    mcfmt = "EVEX.LIG.F3.0F.W0 2F /r(src1, src2)"
)]
#[derive(PartialEq)]
pub struct VcomxssRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub rc: Rc,
    #[dtype]
    pub eflags: Eflags,
}
