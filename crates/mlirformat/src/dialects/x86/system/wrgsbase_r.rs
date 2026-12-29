use super::*;

/// `wrgsbase`（寄存器）
#[mlir::op(
    "x86.wrgsbase_r",
    asmfmt = "wrgsbase $src1:r32 \
        | wrgsbase $src1:r64",
    mcfmt = "F3 0F AE /3(src1) \
        | F3 REX.W 0F AE /3(src1)"
)]
#[derive(PartialEq)]
pub struct WrgsbaseR {
    pub src1: ValueId,
    pub enc: EncVariant,
}
