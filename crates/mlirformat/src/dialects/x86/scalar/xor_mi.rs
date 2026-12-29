use super::*;

/// `xor`（内存、立即数）
#[mlir::op(
    "x86.xor_mi",
    asmfmt = "xor $addr:m16, $imm:imm16 \
        | lock xor $addr:m16, $imm:imm16 \
        | xor $addr:m16, $imm:imm16 \
        | lock xor $addr:m16, $imm:imm16 \
        | xor $addr:m32, $imm:imm32 \
        | lock xor $addr:m32, $imm:imm32 \
        | xor $addr:m32, $imm:imm32 \
        | lock xor $addr:m32, $imm:imm32 \
        | xor $addr:m64, $imm:imm64 \
        | lock xor $addr:m64, $imm:imm64 \
        | xor $addr:m64, $imm:imm64 \
        | lock xor $addr:m64, $imm:imm64 \
        | xor $addr:m8, $imm:imm8 \
        | lock xor $addr:m8, $imm:imm8",
    mcfmt = "66 81 /6(addr) iw(imm) o16 \
        | F0 66 81 /6(addr) iw(imm) o16 \
        | 66 83 /6(addr) ib(imm) o16 \
        | F0 66 83 /6(addr) ib(imm) o16 \
        | 81 /6(addr) id(imm) o32 \
        | F0 81 /6(addr) id(imm) o32 \
        | 83 /6(addr) ib(imm) o32 \
        | F0 83 /6(addr) ib(imm) o32 \
        | REX.W 81 /6(addr) id(imm) \
        | F0 REX.W 81 /6(addr) id(imm) \
        | REX.W 83 /6(addr) ib(imm) \
        | F0 REX.W 83 /6(addr) ib(imm) \
        | 80 /6(addr) ib(imm) \
        | F0 80 /6(addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct XorMi {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
