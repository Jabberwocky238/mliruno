use super::*;

/// `movd`（MMX 寄存器、通用寄存器）
#[mlir::op(
    "x86.movd_xg",
    asmfmt = "movd $dst:mm1, $src1:r32",
    mcfmt = "0F 6E /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct MovdXg {
    pub src1: ValueId,
    #[dtype]
    pub dst: Mmx,
}
