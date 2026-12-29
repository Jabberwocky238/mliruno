use super::*;

/// `cvtss2sd`（寄存器、寄存器）
#[mlir::op(
    "x86.cvtss2sd_rr",
    asmfmt = "cvtss2sd $dst:xmm1, $src2:xmm2",
    mcfmt = "F3 0F 5A /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct Cvtss2sdRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
