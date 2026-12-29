use super::*;

/// `pandn`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.pandn_xx",
    asmfmt = "pandn $dst:mm1, $src2:mm2",
    mcfmt = "0F DF /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PandnXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
