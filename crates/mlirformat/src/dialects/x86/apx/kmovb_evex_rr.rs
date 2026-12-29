use super::*;

/// `kmovb`（寄存器、寄存器）
#[mlir::op(
    "x86.kmovb_evex_rr",
    asmfmt = "{evex} kmovb $dst:k1, $src1:k2",
    mcfmt = "EVEX.128.66.0F.W0 90 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct KmovbEvexRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Kreg,
}
