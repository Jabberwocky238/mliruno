use super::*;

/// `rsqrtss`（寄存器、寄存器）
#[mlir::op(
    "x86.rsqrtss_rr",
    asmfmt = "rsqrtss $dst:xmm1, $src2:xmm2",
    mcfmt = "F3 0F 52 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct RsqrtssRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
