use super::*;

/// `psubb`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.psubb_xx",
    asmfmt = "psubb $dst:mm1, $src2:mm2",
    mcfmt = "0F F8 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PsubbXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
