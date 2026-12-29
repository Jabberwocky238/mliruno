use super::*;

/// `psignw`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.psignw_xx",
    asmfmt = "psignw $dst:mm1, $src2:mm2",
    mcfmt = "0F 38 09 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PsignwXx {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
