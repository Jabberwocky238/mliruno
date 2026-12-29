use super::*;

/// `umonitor`（寄存器）
#[mlir::op(
    "x86.umonitor_r",
    asmfmt = "umonitor $src1:r16 \
        | umonitor $src1:r32 \
        | umonitor $src1:r64",
    mcfmt = "F3 0F AE /6(src1) N.E. a16 \
        | 67 F3 0F AE /6(src1) \
        | F3 0F AE /6(src1)"
)]
#[derive(PartialEq)]
pub struct UmonitorR {
    pub src1: ValueId,
    pub enc: EncVariant,
}
