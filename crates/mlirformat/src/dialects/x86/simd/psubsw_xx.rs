use super::*;

/// `psubsw`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.psubsw_xx",
    asmfmt = "psubsw $dst:mm1, $src2:mm2",
    mcfmt = "0F E9 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PsubswXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
