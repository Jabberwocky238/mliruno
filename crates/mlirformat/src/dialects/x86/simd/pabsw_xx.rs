use super::*;

/// `pabsw`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.pabsw_xx",
    asmfmt = "pabsw $dst:mm1, $src1:mm2",
    mcfmt = "0F 38 1D /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct PabswXx {
    pub src1: ValueId,
    #[dtype]
    pub dst: Mmx,
}
