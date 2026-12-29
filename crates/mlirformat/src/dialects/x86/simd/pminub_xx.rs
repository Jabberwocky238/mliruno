use super::*;

/// `pminub`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.pminub_xx",
    asmfmt = "pminub $dst:mm1, $src2:mm2",
    mcfmt = "0F DA /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PminubXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
