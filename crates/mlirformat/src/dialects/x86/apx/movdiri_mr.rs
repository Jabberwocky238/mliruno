use super::*;

/// `movdiri`（内存、寄存器）
#[mlir::op(
    "x86.movdiri_mr",
    asmfmt = "movdiri $addr:m32, $src1:r32 \
        | movdiri $addr:m64, $src1:r64 \
        | movdiri $addr:m32, $src1:r32 \
        | movdiri $addr:m64, $src1:r64",
    mcfmt = "0F 38 F9 /r(src1, addr) disp8*1 \
        | REX.W 0F 38 F9 /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W0 F9 /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W1 F9 /r(src1, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovdiriMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
