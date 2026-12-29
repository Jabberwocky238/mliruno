use super::*;

/// `ud1`（寄存器、寄存器）
#[mlir::op(
    "x86.ud1_rr",
    asmfmt = "ud1 $src1:r32, $src2:r32 \
        | ud1 $src1:r64, $src2:r64 \
        | ud1 $src1:r16, $src2:r16",
    mcfmt = "0F B9 /r(src1, src2) o32 \
        | REX.W 0F B9 /r(src1, src2) \
        | 66 0F B9 /r(src1, src2) o16"
)]
#[derive(PartialEq)]
pub struct Ud1Rr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
}
