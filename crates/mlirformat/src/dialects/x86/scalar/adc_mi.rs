use super::*;

/// `adc`（内存、立即数）
#[mlir::op(
    "x86.adc_mi",
    asmfmt = "adc $addr:m16, $imm:imm16 \
        | lock adc $addr:m16, $imm:imm16 \
        | adc $addr:m16, $imm:imm16 \
        | lock adc $addr:m16, $imm:imm16 \
        | adc $addr:m32, $imm:imm32 \
        | lock adc $addr:m32, $imm:imm32 \
        | adc $addr:m32, $imm:imm32 \
        | lock adc $addr:m32, $imm:imm32 \
        | adc $addr:m64, $imm:imm64 \
        | lock adc $addr:m64, $imm:imm64 \
        | adc $addr:m64, $imm:imm64 \
        | lock adc $addr:m64, $imm:imm64 \
        | adc $addr:m8, $imm:imm8 \
        | lock adc $addr:m8, $imm:imm8",
    mcfmt = "66 81 /2(addr) iw(imm) o16 \
        | F0 66 81 /2(addr) iw(imm) o16 \
        | 66 83 /2(addr) ib(imm) o16 \
        | F0 66 83 /2(addr) ib(imm) o16 \
        | 81 /2(addr) id(imm) o32 \
        | F0 81 /2(addr) id(imm) o32 \
        | 83 /2(addr) ib(imm) o32 \
        | F0 83 /2(addr) ib(imm) o32 \
        | REX.W 81 /2(addr) id(imm) \
        | F0 REX.W 81 /2(addr) id(imm) \
        | REX.W 83 /2(addr) ib(imm) \
        | F0 REX.W 83 /2(addr) ib(imm) \
        | 80 /2(addr) ib(imm) \
        | F0 80 /2(addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct AdcMi {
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
