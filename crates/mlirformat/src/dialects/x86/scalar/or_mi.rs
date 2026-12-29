use super::*;

/// `or`（内存、立即数）
#[mlir::op(
    "x86.or_mi",
    asmfmt = "or $addr:m16, $imm:imm16 \
        | lock or $addr:m16, $imm:imm16 \
        | or $addr:m16, $imm:imm16 \
        | lock or $addr:m16, $imm:imm16 \
        | or $addr:m32, $imm:imm32 \
        | lock or $addr:m32, $imm:imm32 \
        | or $addr:m32, $imm:imm32 \
        | lock or $addr:m32, $imm:imm32 \
        | or $addr:m64, $imm:imm64 \
        | lock or $addr:m64, $imm:imm64 \
        | or $addr:m64, $imm:imm64 \
        | lock or $addr:m64, $imm:imm64 \
        | or $addr:m8, $imm:imm8 \
        | lock or $addr:m8, $imm:imm8",
    mcfmt = "66 81 /1(addr) iw(imm) o16 \
        | F0 66 81 /1(addr) iw(imm) o16 \
        | 66 83 /1(addr) ib(imm) o16 \
        | F0 66 83 /1(addr) ib(imm) o16 \
        | 81 /1(addr) id(imm) o32 \
        | F0 81 /1(addr) id(imm) o32 \
        | 83 /1(addr) ib(imm) o32 \
        | F0 83 /1(addr) ib(imm) o32 \
        | REX.W 81 /1(addr) id(imm) \
        | F0 REX.W 81 /1(addr) id(imm) \
        | REX.W 83 /1(addr) ib(imm) \
        | F0 REX.W 83 /1(addr) ib(imm) \
        | 80 /1(addr) ib(imm) \
        | F0 80 /1(addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct OrMi {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
