use super::*;

/// `sar`（内存、立即数）
#[mlir::op(
    "x86.sar_nf_mi",
    asmfmt = "{nf} sar $addr:m16, $imm:imm8 \
        | {nf} sar $addr:m32, $imm:imm8 \
        | {nf} sar $addr:m64, $imm:imm8 \
        | {nf} sar $addr:m8, $imm:imm8",
    mcfmt = "EVEX.128.66.MAP4.W0.NF C1 /7(addr) ib(imm) disp8*1 \
        | EVEX.128.MAP4.W0.NF C1 /7(addr) ib(imm) disp8*1 \
        | EVEX.128.MAP4.W1.NF C1 /7(addr) ib(imm) disp8*1 \
        | EVEX.128.MAP4.W0.NF C0 /7(addr) ib(imm) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SarNfMi {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub imm: i64,
    pub enc: EncVariant,
}
