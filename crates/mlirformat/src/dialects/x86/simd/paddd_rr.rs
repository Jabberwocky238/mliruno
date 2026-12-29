use super::*;

/// `paddd`（寄存器、寄存器）
#[mlir::op(
    "x86.paddd_rr",
    asmfmt = "paddd $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F FE /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PadddRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
