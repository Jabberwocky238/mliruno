use super::*;

/// `btr`（内存、寄存器）
#[mlir::op(
    "x86.btr_mr",
    asmfmt = "btr $addr:m16, $src1:r16 \
        | lock btr $addr:m16, $src1:r16 \
        | btr $addr:m32, $src1:r32 \
        | lock btr $addr:m32, $src1:r32 \
        | btr $addr:m64, $src1:r64 \
        | lock btr $addr:m64, $src1:r64",
    mcfmt = "66 0F B3 /r(src1, addr) o16 \
        | F0 66 0F B3 /r(src1, addr) o16 \
        | 0F B3 /r(src1, addr) o32 \
        | F0 0F B3 /r(src1, addr) o32 \
        | REX.W 0F B3 /r(src1, addr) \
        | F0 REX.W 0F B3 /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct BtrMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
