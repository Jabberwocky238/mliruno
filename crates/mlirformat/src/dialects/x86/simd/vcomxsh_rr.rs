use super::*;

/// `vcomxsh`（寄存器、寄存器）
#[mlir::op(
    "x86.vcomxsh_rr",
    asmfmt = "vcomxsh $src1:xmm1, $src2:xmm2 {sae}",
    mcfmt = "EVEX.128.F3.MAP5.W0 2F /r(src1, src2)"
)]
#[derive(PartialEq)]
pub struct VcomxshRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub rc: Rc,
    #[dtype]
    pub eflags: Eflags,
}
