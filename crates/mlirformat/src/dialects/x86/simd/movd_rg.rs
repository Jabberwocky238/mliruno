use super::*;

/// `movd`（寄存器、通用寄存器）
#[mlir::op(
    "x86.movd_rg",
    asmfmt = "movd $dst:xmm1, $src1:r32",
    mcfmt = "66 0F 6E /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct MovdRg {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
