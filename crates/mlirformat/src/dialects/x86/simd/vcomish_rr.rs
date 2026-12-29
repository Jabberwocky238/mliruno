use super::*;

/// `vcomish`（寄存器、寄存器）
#[mlir::op(
    "x86.vcomish_rr",
    asmfmt = "vcomish $src1:xmm1, $src2:xmm2 {sae}",
    mcfmt = "EVEX.LIG.MAP5.W0 2F /r(src1, src2)"
)]
#[derive(PartialEq)]
pub struct VcomishRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub rc: Rc,
    #[dtype]
    pub eflags: Eflags,
}
