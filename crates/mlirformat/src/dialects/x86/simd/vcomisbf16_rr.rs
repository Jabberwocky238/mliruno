use super::*;

/// `vcomisbf16`（寄存器、寄存器）
#[mlir::op(
    "x86.vcomisbf16_rr",
    asmfmt = "vcomisbf16 $src1:xmm1, $src2:xmm2",
    mcfmt = "EVEX.LIG.66.MAP5.W0 2F /r(src1, src2)"
)]
#[derive(PartialEq)]
pub struct Vcomisbf16Rr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub eflags: Eflags,
}
