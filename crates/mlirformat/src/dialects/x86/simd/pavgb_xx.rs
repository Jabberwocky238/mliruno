use super::*;

/// `pavgb`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.pavgb_xx",
    asmfmt = "pavgb $dst:mm1, $src2:mm2",
    mcfmt = "0F E0 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PavgbXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
