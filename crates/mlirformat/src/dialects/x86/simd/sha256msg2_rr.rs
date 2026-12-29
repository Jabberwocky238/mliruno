use super::*;

/// `sha256msg2`（寄存器、寄存器）
#[mlir::op(
    "x86.sha256msg2_rr",
    asmfmt = "sha256msg2 $dst:xmm1, $src2:xmm2",
    mcfmt = "0F 38 CD /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct Sha256msg2Rr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
