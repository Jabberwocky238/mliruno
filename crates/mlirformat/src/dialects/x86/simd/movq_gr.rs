use super::*;

/// `movq`（通用寄存器、寄存器）
#[mlir::op(
    "x86.movq_gr",
    asmfmt = "movq $dst:r64, $src1:xmm2",
    mcfmt = "66 REX.W 0F 7E /r(src1, dst)"
)]
#[derive(PartialEq)]
pub struct MovqGr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Gpr,
}
