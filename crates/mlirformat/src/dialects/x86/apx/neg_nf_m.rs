use super::*;

/// `neg`（内存）
#[mlir::op(
    "x86.neg_nf_m",
    asmfmt = "{nf} neg $addr:m16 \
        | {nf} neg $addr:m32 \
        | {nf} neg $addr:m64 \
        | {nf} neg $addr:m8",
    mcfmt = "EVEX.128.66.MAP4.W0.NF F7 /3(addr) disp8*1 \
        | EVEX.128.MAP4.W0.NF F7 /3(addr) disp8*1 \
        | EVEX.128.MAP4.W1.NF F7 /3(addr) disp8*1 \
        | EVEX.128.MAP4.W0.NF F6 /3(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct NegNfM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
}
