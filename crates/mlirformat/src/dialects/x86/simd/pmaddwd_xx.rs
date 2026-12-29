use super::*;

/// `pmaddwd`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.pmaddwd_xx",
    asmfmt = "pmaddwd $dst:mm1, $src2:mm2",
    mcfmt = "0F F5 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PmaddwdXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
