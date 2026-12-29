use super::*;

/// `btc`（内存、寄存器）
#[mlir::op(
    "x86.btc_mr",
    asmfmt = "btc $addr:m16, $src1:r16 \
        | lock btc $addr:m16, $src1:r16 \
        | btc $addr:m32, $src1:r32 \
        | lock btc $addr:m32, $src1:r32 \
        | btc $addr:m64, $src1:r64 \
        | lock btc $addr:m64, $src1:r64",
    mcfmt = "66 0F BB /r(src1, addr) o16 \
        | F0 66 0F BB /r(src1, addr) o16 \
        | 0F BB /r(src1, addr) o32 \
        | F0 0F BB /r(src1, addr) o32 \
        | REX.W 0F BB /r(src1, addr) \
        | F0 REX.W 0F BB /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct BtcMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
