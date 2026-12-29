use super::*;

/// `and`（内存、立即数）
#[mlir::op(
    "x86.and_nf_mi",
    asmfmt = "{nf} and $addr:m16, $imm:imm16 \
        | {nf} and $addr:m16, $imm:imm16 \
        | {nf} and $addr:m32, $imm:imm32 \
        | {nf} and $addr:m32, $imm:imm32 \
        | {nf} and $addr:m64, $imm:imm64 \
        | {nf} and $addr:m64, $imm:imm64 \
        | {nf} and $addr:m8, $imm:imm8",
    mcfmt = "EVEX.128.66.MAP4.W0.NF 83 /4(addr) ib(imm) disp8*1 \
        | EVEX.128.66.MAP4.W0.NF 81 /4(addr) iw(imm) disp8*1 \
        | EVEX.128.MAP4.W0.NF 83 /4(addr) ib(imm) disp8*1 \
        | EVEX.128.MAP4.W0.NF 81 /4(addr) id(imm) disp8*1 \
        | EVEX.128.MAP4.W1.NF 81 /4(addr) id(imm) disp8*1 \
        | EVEX.128.MAP4.W1.NF 83 /4(addr) ib(imm) disp8*1 \
        | EVEX.128.MAP4.W0.NF 80 /4(addr) ib(imm) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct AndNfMi {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub imm: i64,
    pub enc: EncVariant,
}
