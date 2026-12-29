use super::*;

/// `vucomish`（寄存器、寄存器）
#[mlir::op(
    "x86.vucomish_rr",
    asmfmt = "vucomish $src1:xmm1, $src2:xmm2 {sae}",
    mcfmt = "EVEX.LIG.MAP5.W0 2E /r(src1, src2)"
)]
#[derive(PartialEq)]
pub struct VucomishRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub rc: Rc,
    #[dtype]
    pub eflags: Eflags,
}
