use super::*;

/// `mov`（控制寄存器、寄存器）
#[mlir::op(
    "x86.mov_cr",
    asmfmt = "mov $sreg:cr, $src1:r32 \
        | mov $sreg:cr, $src1:r64",
    mcfmt = "0F 22 /r(sreg, src1) N.E. \
        | 0F 22 /r(sreg, src1)"
)]
#[derive(PartialEq)]
pub struct MovCr {
    pub src1: ValueId,
    pub sreg: u8,
    pub enc: EncVariant,
}
