use super::*;

/// `sbb`（内存、立即数）
#[mlir::op(
    "x86.sbb_mi",
    asmfmt = "sbb $addr:m16, $imm:imm16 \
        | lock sbb $addr:m16, $imm:imm16 \
        | sbb $addr:m16, $imm:imm16 \
        | lock sbb $addr:m16, $imm:imm16 \
        | sbb $addr:m32, $imm:imm32 \
        | lock sbb $addr:m32, $imm:imm32 \
        | sbb $addr:m32, $imm:imm32 \
        | lock sbb $addr:m32, $imm:imm32 \
        | sbb $addr:m64, $imm:imm64 \
        | lock sbb $addr:m64, $imm:imm64 \
        | sbb $addr:m64, $imm:imm64 \
        | lock sbb $addr:m64, $imm:imm64 \
        | sbb $addr:m8, $imm:imm8 \
        | lock sbb $addr:m8, $imm:imm8",
    mcfmt = "66 81 /3(addr) iw(imm) o16 \
        | F0 66 81 /3(addr) iw(imm) o16 \
        | 66 83 /3(addr) ib(imm) o16 \
        | F0 66 83 /3(addr) ib(imm) o16 \
        | 81 /3(addr) id(imm) o32 \
        | F0 81 /3(addr) id(imm) o32 \
        | 83 /3(addr) ib(imm) o32 \
        | F0 83 /3(addr) ib(imm) o32 \
        | REX.W 81 /3(addr) id(imm) \
        | F0 REX.W 81 /3(addr) id(imm) \
        | REX.W 83 /3(addr) ib(imm) \
        | F0 REX.W 83 /3(addr) ib(imm) \
        | 80 /3(addr) ib(imm) \
        | F0 80 /3(addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SbbMi {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
