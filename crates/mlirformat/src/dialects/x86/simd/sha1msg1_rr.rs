use super::*;

/// `sha1msg1`（寄存器、寄存器）
#[mlir::op(
    "x86.sha1msg1_rr",
    asmfmt = "sha1msg1 $dst:xmm1, $src2:xmm2",
    mcfmt = "0F 38 C9 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct Sha1msg1Rr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
