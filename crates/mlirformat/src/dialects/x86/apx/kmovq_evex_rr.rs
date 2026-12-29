use super::*;

/// `kmovq`（寄存器、寄存器）
#[mlir::op(
    "x86.kmovq_evex_rr",
    asmfmt = "{evex} kmovq $dst:k1, $src1:k2",
    mcfmt = "EVEX.128.0F.W1 90 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct KmovqEvexRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Kreg,
}
