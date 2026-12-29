use super::*;

/// `paddusw`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.paddusw_xx",
    asmfmt = "paddusw $dst:mm1, $src2:mm2",
    mcfmt = "0F DD /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PadduswXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
