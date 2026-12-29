use super::*;

/// `sbb`（内存、立即数）
#[mlir::op(
    "x86.sbb_evex_mi",
    asmfmt = "{evex} sbb $addr:m16, $imm:imm16 \
        | {evex} sbb $addr:m16, $imm:imm16 \
        | {evex} sbb $addr:m32, $imm:imm32 \
        | {evex} sbb $addr:m32, $imm:imm32 \
        | {evex} sbb $addr:m64, $imm:imm64 \
        | {evex} sbb $addr:m64, $imm:imm64 \
        | {evex} sbb $addr:m8, $imm:imm8",
    mcfmt = "EVEX.128.66.MAP4.W0 83 /3(addr) ib(imm) disp8*1 \
        | EVEX.128.66.MAP4.W0 81 /3(addr) iw(imm) disp8*1 \
        | EVEX.128.MAP4.W0 83 /3(addr) ib(imm) disp8*1 \
        | EVEX.128.MAP4.W0 81 /3(addr) id(imm) disp8*1 \
        | EVEX.128.MAP4.W1 81 /3(addr) id(imm) disp8*1 \
        | EVEX.128.MAP4.W1 83 /3(addr) ib(imm) disp8*1 \
        | EVEX.128.MAP4.W0 80 /3(addr) ib(imm) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SbbEvexMi {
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
