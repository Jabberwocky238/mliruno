use super::*;

/// `vcomxsd`（寄存器、寄存器）
#[mlir::op(
    "x86.vcomxsd_rr",
    asmfmt = "vcomxsd $src1:xmm1, $src2:xmm2 {sae}",
    mcfmt = "EVEX.LIG.F2.0F.W1 2F /r(src1, src2)"
)]
#[derive(PartialEq)]
pub struct VcomxsdRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub rc: Rc,
    #[dtype]
    pub eflags: Eflags,
}
