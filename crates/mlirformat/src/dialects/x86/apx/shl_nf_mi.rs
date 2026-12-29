use super::*;

/// `shl`（内存、立即数）
#[mlir::op(
    "x86.shl_nf_mi",
    asmfmt = "{nf} shl $addr:m16, $imm:imm8 \
        | {nf} shl $addr:m32, $imm:imm8 \
        | {nf} shl $addr:m64, $imm:imm8 \
        | {nf} shl $addr:m8, $imm:imm8",
    mcfmt = "EVEX.128.66.MAP4.W0.NF C1 /4(addr) ib(imm) disp8*1 \
        | EVEX.128.MAP4.W0.NF C1 /4(addr) ib(imm) disp8*1 \
        | EVEX.128.MAP4.W1.NF C1 /4(addr) ib(imm) disp8*1 \
        | EVEX.128.MAP4.W0.NF C0 /4(addr) ib(imm) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ShlNfMi {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub imm: i64,
    pub enc: EncVariant,
}
