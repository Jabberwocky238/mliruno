use super::*;

/// `add`（内存、立即数）
#[mlir::op(
    "x86.add_mi",
    asmfmt = "add $addr:m16, $imm:imm16 \
        | lock add $addr:m16, $imm:imm16 \
        | add $addr:m16, $imm:imm16 \
        | lock add $addr:m16, $imm:imm16 \
        | add $addr:m32, $imm:imm32 \
        | lock add $addr:m32, $imm:imm32 \
        | add $addr:m32, $imm:imm32 \
        | lock add $addr:m32, $imm:imm32 \
        | add $addr:m64, $imm:imm64 \
        | lock add $addr:m64, $imm:imm64 \
        | add $addr:m64, $imm:imm64 \
        | lock add $addr:m64, $imm:imm64 \
        | add $addr:m8, $imm:imm8 \
        | lock add $addr:m8, $imm:imm8",
    mcfmt = "66 81 /0(addr) iw(imm) o16 \
        | F0 66 81 /0(addr) iw(imm) o16 \
        | 66 83 /0(addr) ib(imm) o16 \
        | F0 66 83 /0(addr) ib(imm) o16 \
        | 81 /0(addr) id(imm) o32 \
        | F0 81 /0(addr) id(imm) o32 \
        | 83 /0(addr) ib(imm) o32 \
        | F0 83 /0(addr) ib(imm) o32 \
        | REX.W 81 /0(addr) id(imm) \
        | F0 REX.W 81 /0(addr) id(imm) \
        | REX.W 83 /0(addr) ib(imm) \
        | F0 REX.W 83 /0(addr) ib(imm) \
        | 80 /0(addr) ib(imm) \
        | F0 80 /0(addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct AddMi {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
