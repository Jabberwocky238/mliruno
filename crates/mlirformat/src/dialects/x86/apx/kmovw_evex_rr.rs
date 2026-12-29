use super::*;

/// `kmovw`（寄存器、寄存器）
#[mlir::op(
    "x86.kmovw_evex_rr",
    asmfmt = "{evex} kmovw $dst:k1, $src1:k2",
    mcfmt = "EVEX.128.0F.W0 90 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct KmovwEvexRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Kreg,
}
