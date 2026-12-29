use super::*;

/// `psrad`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.psrad_xx",
    asmfmt = "psrad $dst:mm1, $src2:mm2",
    mcfmt = "0F E2 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PsradXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
