use super::*;

/// `mov`（调试寄存器、寄存器）
#[mlir::op(
    "x86.mov_dr",
    asmfmt = "mov $sreg:dr, $src1:r32 \
        | mov $sreg:dr, $src1:r64",
    mcfmt = "0F 23 /r(sreg, src1) N.E. \
        | 0F 23 /r(sreg, src1)"
)]
#[derive(PartialEq)]
pub struct MovDr {
    pub src1: ValueId,
    pub sreg: u8,
    pub enc: EncVariant,
}
