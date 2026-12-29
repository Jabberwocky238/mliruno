use super::*;

/// `pminsw`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.pminsw_xx",
    asmfmt = "pminsw $dst:mm1, $src2:mm2",
    mcfmt = "0F EA /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PminswXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
