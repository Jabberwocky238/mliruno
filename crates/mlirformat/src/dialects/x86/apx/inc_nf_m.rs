use super::*;

/// `inc`（内存）
#[mlir::op(
    "x86.inc_nf_m",
    asmfmt = "{nf} inc $addr:m16 \
        | {nf} inc $addr:m32 \
        | {nf} inc $addr:m64 \
        | {nf} inc $addr:m8",
    mcfmt = "EVEX.128.66.MAP4.W0.NF FF /0(addr) disp8*1 \
        | EVEX.128.MAP4.W0.NF FF /0(addr) disp8*1 \
        | EVEX.128.MAP4.W1.NF FF /0(addr) disp8*1 \
        | EVEX.128.MAP4.W0.NF FE /0(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct IncNfM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
}
