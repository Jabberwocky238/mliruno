use super::*;

/// `pshufb`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.pshufb_xx",
    asmfmt = "pshufb $dst:mm1, $src2:mm2",
    mcfmt = "0F 38 00 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PshufbXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
