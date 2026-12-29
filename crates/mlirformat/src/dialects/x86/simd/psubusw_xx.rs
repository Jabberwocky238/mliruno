use super::*;

/// `psubusw`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.psubusw_xx",
    asmfmt = "psubusw $dst:mm1, $src2:mm2",
    mcfmt = "0F D9 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PsubuswXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
