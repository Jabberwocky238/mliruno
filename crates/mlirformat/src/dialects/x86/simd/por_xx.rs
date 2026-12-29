use super::*;

/// `por`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.por_xx",
    asmfmt = "por $dst:mm1, $src2:mm2",
    mcfmt = "0F EB /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PorXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
