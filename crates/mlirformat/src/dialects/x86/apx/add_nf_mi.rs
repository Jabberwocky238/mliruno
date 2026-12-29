use super::*;

/// `add`（内存、立即数）
#[mlir::op(
    "x86.add_nf_mi",
    asmfmt = "{nf} add $addr:m16, $imm:imm16 \
        | {nf} add $addr:m16, $imm:imm16 \
        | {nf} add $addr:m32, $imm:imm32 \
        | {nf} add $addr:m32, $imm:imm32 \
        | {nf} add $addr:m64, $imm:imm64 \
        | {nf} add $addr:m64, $imm:imm64 \
        | {nf} add $addr:m8, $imm:imm8",
    mcfmt = "EVEX.128.66.MAP4.W0.NF 83 /0(addr) ib(imm) disp8*1 \
        | EVEX.128.66.MAP4.W0.NF 81 /0(addr) iw(imm) disp8*1 \
        | EVEX.128.MAP4.W0.NF 83 /0(addr) ib(imm) disp8*1 \
        | EVEX.128.MAP4.W0.NF 81 /0(addr) id(imm) disp8*1 \
        | EVEX.128.MAP4.W1.NF 81 /0(addr) id(imm) disp8*1 \
        | EVEX.128.MAP4.W1.NF 83 /0(addr) ib(imm) disp8*1 \
        | EVEX.128.MAP4.W0.NF 80 /0(addr) ib(imm) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct AddNfMi {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub imm: i64,
    pub enc: EncVariant,
}
