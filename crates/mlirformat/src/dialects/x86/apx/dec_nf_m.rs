use super::*;

/// `dec`（内存）
#[mlir::op(
    "x86.dec_nf_m",
    asmfmt = "{nf} dec $addr:m16 \
        | {nf} dec $addr:m32 \
        | {nf} dec $addr:m64 \
        | {nf} dec $addr:m8",
    mcfmt = "EVEX.128.66.MAP4.W0.NF FF /1(addr) disp8*1 \
        | EVEX.128.MAP4.W0.NF FF /1(addr) disp8*1 \
        | EVEX.128.MAP4.W1.NF FF /1(addr) disp8*1 \
        | EVEX.128.MAP4.W0.NF FE /1(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct DecNfM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
}
