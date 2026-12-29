use super::*;

/// `ror`（内存、立即数）
#[mlir::op(
    "x86.ror_nf_mi",
    asmfmt = "{nf} ror $addr:m16, $imm:imm8 \
        | {nf} ror $addr:m32, $imm:imm8 \
        | {nf} ror $addr:m64, $imm:imm8 \
        | {nf} ror $addr:m8, $imm:imm8",
    mcfmt = "EVEX.128.66.MAP4.W0.NF C1 /1(addr) ib(imm) disp8*1 \
        | EVEX.128.MAP4.W0.NF C1 /1(addr) ib(imm) disp8*1 \
        | EVEX.128.MAP4.W1.NF C1 /1(addr) ib(imm) disp8*1 \
        | EVEX.128.MAP4.W0.NF C0 /1(addr) ib(imm) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct RorNfMi {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub imm: i64,
    pub enc: EncVariant,
}
