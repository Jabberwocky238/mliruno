use super::*;

/// `pmaxub`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.pmaxub_xx",
    asmfmt = "pmaxub $dst:mm1, $src2:mm2",
    mcfmt = "0F DE /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PmaxubXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
