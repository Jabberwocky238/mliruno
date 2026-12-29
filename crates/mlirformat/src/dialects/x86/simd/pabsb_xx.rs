use super::*;

/// `pabsb`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.pabsb_xx",
    asmfmt = "pabsb $dst:mm1, $src1:mm2",
    mcfmt = "0F 38 1C /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct PabsbXx {
    pub src1: ValueId,
    #[dtype]
    pub dst: Mmx,
}
