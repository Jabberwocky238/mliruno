use super::*;

/// `and`（内存、立即数）
#[mlir::op(
    "x86.and_mi",
    asmfmt = "and $addr:m16, $imm:imm16 \
        | lock and $addr:m16, $imm:imm16 \
        | and $addr:m16, $imm:imm16 \
        | lock and $addr:m16, $imm:imm16 \
        | and $addr:m32, $imm:imm32 \
        | lock and $addr:m32, $imm:imm32 \
        | and $addr:m32, $imm:imm32 \
        | lock and $addr:m32, $imm:imm32 \
        | and $addr:m64, $imm:imm64 \
        | lock and $addr:m64, $imm:imm64 \
        | and $addr:m64, $imm:imm64 \
        | lock and $addr:m64, $imm:imm64 \
        | and $addr:m8, $imm:imm8 \
        | lock and $addr:m8, $imm:imm8",
    mcfmt = "66 81 /4(addr) iw(imm) o16 \
        | F0 66 81 /4(addr) iw(imm) o16 \
        | 66 83 /4(addr) ib(imm) o16 \
        | F0 66 83 /4(addr) ib(imm) o16 \
        | 81 /4(addr) id(imm) o32 \
        | F0 81 /4(addr) id(imm) o32 \
        | 83 /4(addr) ib(imm) o32 \
        | F0 83 /4(addr) ib(imm) o32 \
        | REX.W 81 /4(addr) id(imm) \
        | F0 REX.W 81 /4(addr) id(imm) \
        | REX.W 83 /4(addr) ib(imm) \
        | F0 REX.W 83 /4(addr) ib(imm) \
        | 80 /4(addr) ib(imm) \
        | F0 80 /4(addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct AndMi {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
