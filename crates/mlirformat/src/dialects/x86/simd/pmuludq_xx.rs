use super::*;

/// `pmuludq`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.pmuludq_xx",
    asmfmt = "pmuludq $dst:mm1, $src2:mm2",
    mcfmt = "0F F4 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PmuludqXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
