use super::*;

/// `paddd`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.paddd_xx",
    asmfmt = "paddd $dst:mm1, $src2:mm2",
    mcfmt = "0F FE /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PadddXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
