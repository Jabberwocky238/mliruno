use super::*;

/// `psubq`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.psubq_xx",
    asmfmt = "psubq $dst:mm1, $src2:mm2",
    mcfmt = "0F FB /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PsubqXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
