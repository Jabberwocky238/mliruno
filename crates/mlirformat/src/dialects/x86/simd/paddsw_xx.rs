use super::*;

/// `paddsw`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.paddsw_xx",
    asmfmt = "paddsw $dst:mm1, $src2:mm2",
    mcfmt = "0F ED /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PaddswXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
