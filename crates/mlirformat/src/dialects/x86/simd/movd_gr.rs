use super::*;

/// `movd`（通用寄存器、寄存器）
#[mlir::op(
    "x86.movd_gr",
    asmfmt = "movd $dst:r32, $src1:xmm2",
    mcfmt = "66 0F 7E /r(src1, dst)"
)]
#[derive(PartialEq)]
pub struct MovdGr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Gpr,
}
