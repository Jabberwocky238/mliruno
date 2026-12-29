use super::*;

/// `pand`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.pand_xx",
    asmfmt = "pand $dst:mm1, $src2:mm2",
    mcfmt = "0F DB /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PandXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
