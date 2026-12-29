use super::*;

/// `paddq`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.paddq_xx",
    asmfmt = "paddq $dst:mm1, $src2:mm2",
    mcfmt = "0F D4 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PaddqXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
