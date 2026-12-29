use super::*;

/// `movbe`（内存、寄存器）
#[mlir::op(
    "x86.movbe_mr",
    asmfmt = "movbe $addr:m16, $src1:r16 \
        | movbe $addr:m32, $src1:r32 \
        | movbe $addr:m64, $src1:r64 \
        | movbe $addr:m16, $src1:r16 \
        | movbe $addr:m32, $src1:r32 \
        | movbe $addr:m64, $src1:r64",
    mcfmt = "66 0F 38 F1 /r(src1, addr) o16 disp8*1 \
        | 0F 38 F1 /r(src1, addr) o32 disp8*1 \
        | REX.W 0F 38 F1 /r(src1, addr) disp8*1 \
        | EVEX.128.66.MAP4.W0 61 /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W0 61 /r(src1, addr) disp8*1 \
        | EVEX.128.MAP4.W1 61 /r(src1, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovbeMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
