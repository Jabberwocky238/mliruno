use super::*;

/// `shr`（内存）
#[mlir::op(
    "x86.shr_nf_m",
    asmfmt = "{nf} shr $addr:m16 \
        | {nf} shr $addr:m32 \
        | {nf} shr $addr:m64 \
        | {nf} shr $addr:m8",
    mcfmt = "EVEX.128.66.MAP4.W0.NF D1 /5(addr) disp8*1 \
        | EVEX.128.MAP4.W0.NF D1 /5(addr) disp8*1 \
        | EVEX.128.MAP4.W1.NF D1 /5(addr) disp8*1 \
        | EVEX.128.MAP4.W0.NF D0 /5(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ShrNfM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
}
