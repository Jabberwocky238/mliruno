use super::*;

/// `ror`（内存、写死的操作数）
#[mlir::op(
    "x86.ror_nf_mf",
    asmfmt = "{nf} ror $addr:m16, <cl> \
        | {nf} ror $addr:m32, <cl> \
        | {nf} ror $addr:m64, <cl> \
        | {nf} ror $addr:m8, <cl>",
    mcfmt = "EVEX.128.66.MAP4.W0.NF D3 /1(addr) disp8*1 \
        | EVEX.128.MAP4.W0.NF D3 /1(addr) disp8*1 \
        | EVEX.128.MAP4.W1.NF D3 /1(addr) disp8*1 \
        | EVEX.128.MAP4.W0.NF D2 /1(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct RorNfMf {
    pub cl: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
}
