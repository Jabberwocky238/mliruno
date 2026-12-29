use super::*;

/// `llwpcb`（寄存器）
#[mlir::op(
    "x86.llwpcb_r",
    asmfmt = "llwpcb $src1:r32 \
        | llwpcb $src1:r64",
    mcfmt = "XOP.128.09.W0 12 /0(src1) \
        | XOP.128.09.W1 12 /0(src1)"
)]
#[derive(PartialEq)]
pub struct LlwpcbR {
    pub src1: ValueId,
    pub enc: EncVariant,
}
