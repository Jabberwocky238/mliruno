use super::*;

/// `pabsd`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.pabsd_xx",
    asmfmt = "pabsd $dst:mm1, $src1:mm2",
    mcfmt = "0F 38 1E /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct PabsdXx {
    pub src1: ValueId,
    #[dtype]
    pub dst: Mmx,
}
