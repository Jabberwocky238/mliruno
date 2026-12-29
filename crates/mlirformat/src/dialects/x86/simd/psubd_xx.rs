use super::*;

/// `psubd`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.psubd_xx",
    asmfmt = "psubd $dst:mm1, $src2:mm2",
    mcfmt = "0F FA /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PsubdXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
