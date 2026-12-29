use super::*;

/// `bts`（内存、寄存器）
#[mlir::op(
    "x86.bts_mr",
    asmfmt = "bts $addr:m16, $src1:r16 \
        | lock bts $addr:m16, $src1:r16 \
        | bts $addr:m32, $src1:r32 \
        | lock bts $addr:m32, $src1:r32 \
        | bts $addr:m64, $src1:r64 \
        | lock bts $addr:m64, $src1:r64",
    mcfmt = "66 0F AB /r(src1, addr) o16 \
        | F0 66 0F AB /r(src1, addr) o16 \
        | 0F AB /r(src1, addr) o32 \
        | F0 0F AB /r(src1, addr) o32 \
        | REX.W 0F AB /r(src1, addr) \
        | F0 REX.W 0F AB /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct BtsMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
