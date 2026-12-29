use super::*;

/// `psignb`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.psignb_xx",
    asmfmt = "psignb $dst:mm1, $src2:mm2",
    mcfmt = "0F 38 08 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PsignbXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
