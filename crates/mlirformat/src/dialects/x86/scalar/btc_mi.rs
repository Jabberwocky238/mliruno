use super::*;

/// `btc`（内存、立即数）
#[mlir::op(
    "x86.btc_mi",
    asmfmt = "btc $addr:m16, $imm:imm8 \
        | lock btc $addr:m16, $imm:imm8 \
        | btc $addr:m32, $imm:imm8 \
        | lock btc $addr:m32, $imm:imm8 \
        | btc $addr:m64, $imm:imm8 \
        | lock btc $addr:m64, $imm:imm8",
    mcfmt = "66 0F BA /7(addr) ib(imm) o16 \
        | F0 66 0F BA /7(addr) ib(imm) o16 \
        | 0F BA /7(addr) ib(imm) o32 \
        | F0 0F BA /7(addr) ib(imm) o32 \
        | REX.W 0F BA /7(addr) ib(imm) \
        | F0 REX.W 0F BA /7(addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct BtcMi {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
