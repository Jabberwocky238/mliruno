use super::*;

/// `ror`（内存）
#[mlir::op(
    "x86.ror_nf_m",
    asmfmt = "{nf} ror $addr:m16 \
        | {nf} ror $addr:m32 \
        | {nf} ror $addr:m64 \
        | {nf} ror $addr:m8",
    mcfmt = "EVEX.128.66.MAP4.W0.NF D1 /1(addr) disp8*1 \
        | EVEX.128.MAP4.W0.NF D1 /1(addr) disp8*1 \
        | EVEX.128.MAP4.W1.NF D1 /1(addr) disp8*1 \
        | EVEX.128.MAP4.W0.NF D0 /1(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct RorNfM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
}
