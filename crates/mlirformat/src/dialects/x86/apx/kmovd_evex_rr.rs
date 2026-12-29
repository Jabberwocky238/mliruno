use super::*;

/// `kmovd`（寄存器、寄存器）
#[mlir::op(
    "x86.kmovd_evex_rr",
    asmfmt = "{evex} kmovd $dst:k1, $src1:k2",
    mcfmt = "EVEX.128.66.0F.W1 90 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct KmovdEvexRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Kreg,
}
