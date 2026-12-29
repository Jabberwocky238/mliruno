use super::*;

/// `incsspd`（寄存器）
#[mlir::op(
    "x86.incsspd_r",
    asmfmt = "incsspd $src1:r32",
    mcfmt = "F3 0F AE /5(src1)"
)]
#[derive(PartialEq)]
pub struct IncsspdR {
    pub src1: ValueId,
}
