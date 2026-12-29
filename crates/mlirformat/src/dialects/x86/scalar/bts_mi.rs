use super::*;

/// `bts`（内存、立即数）
#[mlir::op(
    "x86.bts_mi",
    asmfmt = "bts $addr:m16, $imm:imm8 \
        | lock bts $addr:m16, $imm:imm8 \
        | bts $addr:m32, $imm:imm8 \
        | lock bts $addr:m32, $imm:imm8 \
        | bts $addr:m64, $imm:imm8 \
        | lock bts $addr:m64, $imm:imm8",
    mcfmt = "66 0F BA /5(addr) ib(imm) o16 \
        | F0 66 0F BA /5(addr) ib(imm) o16 \
        | 0F BA /5(addr) ib(imm) o32 \
        | F0 0F BA /5(addr) ib(imm) o32 \
        | REX.W 0F BA /5(addr) ib(imm) \
        | F0 REX.W 0F BA /5(addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct BtsMi {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
