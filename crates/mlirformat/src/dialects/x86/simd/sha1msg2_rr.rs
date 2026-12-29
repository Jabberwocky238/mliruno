use super::*;

/// `sha1msg2`（寄存器、寄存器）
#[mlir::op(
    "x86.sha1msg2_rr",
    asmfmt = "sha1msg2 $dst:xmm1, $src2:xmm2",
    mcfmt = "0F 38 CA /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct Sha1msg2Rr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
