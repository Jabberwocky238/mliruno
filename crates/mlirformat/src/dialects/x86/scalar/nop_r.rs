use super::*;

/// `nop`（寄存器）
#[mlir::op(
    "x86.nop_r",
    asmfmt = "nop $src1:r32 \
        | nop $src1:r64 \
        | nop $src1:r16",
    mcfmt = "0F 1F /0(src1) o32 \
        | REX.W 0F 1F /0(src1) \
        | 66 0F 1F /0(src1) o16"
)]
#[derive(PartialEq)]
pub struct NopR {
    pub src1: ValueId,
    pub enc: EncVariant,
}
