use super::*;

/// `incsspq`（寄存器）
#[mlir::op(
    "x86.incsspq_r",
    asmfmt = "incsspq $src1:r64",
    mcfmt = "F3 REX.W 0F AE /5(src1)"
)]
#[derive(PartialEq)]
pub struct IncsspqR {
    pub src1: ValueId,
}
