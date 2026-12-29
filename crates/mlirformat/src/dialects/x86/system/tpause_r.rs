use super::*;

/// `tpause`（寄存器）
#[mlir::op(
    "x86.tpause_r",
    asmfmt = "tpause $src1:r32",
    mcfmt = "66 0F AE /6(src1)"
)]
#[derive(PartialEq)]
pub struct TpauseR {
    pub src1: ValueId,
    pub eax: ValueId,
    pub edx: ValueId,
    #[dtype]
    pub eflags: Eflags,
}
