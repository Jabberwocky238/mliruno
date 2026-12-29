use super::*;

/// `psllw`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.psllw_xx",
    asmfmt = "psllw $dst:mm1, $src2:mm2",
    mcfmt = "0F F1 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PsllwXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
