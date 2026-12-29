use super::*;

/// `pxor`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.pxor_xx",
    asmfmt = "pxor $dst:mm1, $src2:mm2",
    mcfmt = "0F EF /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PxorXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
