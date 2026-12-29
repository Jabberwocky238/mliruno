use super::*;

/// `wrfsbase`（寄存器）
#[mlir::op(
    "x86.wrfsbase_r",
    asmfmt = "wrfsbase $src1:r32 \
        | wrfsbase $src1:r64",
    mcfmt = "F3 0F AE /2(src1) \
        | F3 REX.W 0F AE /2(src1)"
)]
#[derive(PartialEq)]
pub struct WrfsbaseR {
    pub src1: ValueId,
    pub enc: EncVariant,
}
