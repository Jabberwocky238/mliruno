use super::*;

/// `ptwrite`（寄存器）
#[mlir::op(
    "x86.ptwrite_r",
    asmfmt = "ptwrite $src1:r64 \
        | ptwrite $src1:r32",
    mcfmt = "F3 REX.W 0F AE /4(src1) \
        | F3 0F AE /4(src1)"
)]
#[derive(PartialEq)]
pub struct PtwriteR {
    pub src1: ValueId,
    pub enc: EncVariant,
}
