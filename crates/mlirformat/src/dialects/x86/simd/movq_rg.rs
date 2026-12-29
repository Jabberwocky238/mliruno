use super::*;

/// `movq`（寄存器、通用寄存器）
#[mlir::op(
    "x86.movq_rg",
    asmfmt = "movq $dst:xmm1, $src1:r64",
    mcfmt = "66 REX.W 0F 6E /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct MovqRg {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
