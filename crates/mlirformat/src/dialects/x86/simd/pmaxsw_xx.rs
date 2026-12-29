use super::*;

/// `pmaxsw`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.pmaxsw_xx",
    asmfmt = "pmaxsw $dst:mm1, $src2:mm2",
    mcfmt = "0F EE /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PmaxswXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
