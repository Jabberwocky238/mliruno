use super::*;

/// `sub`（内存、立即数）
#[mlir::op(
    "x86.sub_mi",
    asmfmt = "sub $addr:m16, $imm:imm16 \
        | lock sub $addr:m16, $imm:imm16 \
        | sub $addr:m16, $imm:imm16 \
        | lock sub $addr:m16, $imm:imm16 \
        | sub $addr:m32, $imm:imm32 \
        | lock sub $addr:m32, $imm:imm32 \
        | sub $addr:m32, $imm:imm32 \
        | lock sub $addr:m32, $imm:imm32 \
        | sub $addr:m64, $imm:imm64 \
        | lock sub $addr:m64, $imm:imm64 \
        | sub $addr:m64, $imm:imm64 \
        | lock sub $addr:m64, $imm:imm64 \
        | sub $addr:m8, $imm:imm8 \
        | lock sub $addr:m8, $imm:imm8",
    mcfmt = "66 81 /5(addr) iw(imm) o16 \
        | F0 66 81 /5(addr) iw(imm) o16 \
        | 66 83 /5(addr) ib(imm) o16 \
        | F0 66 83 /5(addr) ib(imm) o16 \
        | 81 /5(addr) id(imm) o32 \
        | F0 81 /5(addr) id(imm) o32 \
        | 83 /5(addr) ib(imm) o32 \
        | F0 83 /5(addr) ib(imm) o32 \
        | REX.W 81 /5(addr) id(imm) \
        | F0 REX.W 81 /5(addr) id(imm) \
        | REX.W 83 /5(addr) ib(imm) \
        | F0 REX.W 83 /5(addr) ib(imm) \
        | 80 /5(addr) ib(imm) \
        | F0 80 /5(addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SubMi {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
