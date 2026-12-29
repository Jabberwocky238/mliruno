use super::*;

/// `phaddsw`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.phaddsw_xx",
    asmfmt = "phaddsw $dst:mm1, $src2:mm2",
    mcfmt = "0F 38 03 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PhaddswXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
