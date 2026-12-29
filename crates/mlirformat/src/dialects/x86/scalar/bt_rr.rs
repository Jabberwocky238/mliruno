use super::*;

/// `bt`（寄存器、寄存器）
#[mlir::op(
    "x86.bt_rr",
    asmfmt = "bt $src1:r16, $src2:r16 \
        | bt $src1:r32, $src2:r32 \
        | bt $src1:r64, $src2:r64",
    mcfmt = "66 0F A3 /r(src2, src1) o16 \
        | 0F A3 /r(src2, src1) o32 \
        | REX.W 0F A3 /r(src2, src1)"
)]
#[derive(PartialEq)]
pub struct BtRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
