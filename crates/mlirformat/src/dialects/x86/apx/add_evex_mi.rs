use super::*;

/// `add`（内存、立即数）
#[mlir::op(
    "x86.add_evex_mi",
    asmfmt = "{evex} add $addr:m16, $imm:imm16 \
        | {evex} add $addr:m16, $imm:imm16 \
        | {evex} add $addr:m32, $imm:imm32 \
        | {evex} add $addr:m32, $imm:imm32 \
        | {evex} add $addr:m64, $imm:imm64 \
        | {evex} add $addr:m64, $imm:imm64 \
        | {evex} add $addr:m8, $imm:imm8",
    mcfmt = "EVEX.128.66.MAP4.W0 83 /0(addr) ib(imm) disp8*1 \
        | EVEX.128.66.MAP4.W0 81 /0(addr) iw(imm) disp8*1 \
        | EVEX.128.MAP4.W0 83 /0(addr) ib(imm) disp8*1 \
        | EVEX.128.MAP4.W0 81 /0(addr) id(imm) disp8*1 \
        | EVEX.128.MAP4.W1 81 /0(addr) id(imm) disp8*1 \
        | EVEX.128.MAP4.W1 83 /0(addr) ib(imm) disp8*1 \
        | EVEX.128.MAP4.W0 80 /0(addr) ib(imm) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct AddEvexMi {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
