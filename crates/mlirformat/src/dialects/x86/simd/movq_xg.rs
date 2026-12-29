use super::*;

/// `movq`（MMX 寄存器、通用寄存器）
#[mlir::op(
    "x86.movq_xg",
    asmfmt = "movq $dst:mm1, $src1:r64",
    mcfmt = "REX.W 0F 6E /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct MovqXg {
    pub src1: ValueId,
    #[dtype]
    pub dst: Mmx,
}
