use super::*;

/// `mov`（段寄存器、寄存器）
#[mlir::op(
    "x86.mov_yr",
    asmfmt = "mov $sreg:sreg, $src1:r16 \
        | mov $sreg:sreg, $src1:r32 \
        | mov $sreg:sreg, $src1:r64",
    mcfmt = "66 8E /r(sreg, src1) o16 \
        | 8E /r(sreg, src1) o32 \
        | REX.W 8E /r(sreg, src1)"
)]
#[derive(PartialEq)]
pub struct MovYr {
    pub src1: ValueId,
    pub sreg: u8,
    pub enc: EncVariant,
}
