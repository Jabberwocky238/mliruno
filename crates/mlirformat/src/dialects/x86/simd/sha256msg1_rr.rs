use super::*;

/// `sha256msg1`（寄存器、寄存器）
#[mlir::op(
    "x86.sha256msg1_rr",
    asmfmt = "sha256msg1 $dst:xmm1, $src2:xmm2",
    mcfmt = "0F 38 CC /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct Sha256msg1Rr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
