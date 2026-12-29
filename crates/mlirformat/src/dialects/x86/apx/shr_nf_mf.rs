use super::*;

/// `shr`（内存、写死的操作数）
#[mlir::op(
    "x86.shr_nf_mf",
    asmfmt = "{nf} shr $addr:m16, <cl> \
        | {nf} shr $addr:m32, <cl> \
        | {nf} shr $addr:m64, <cl> \
        | {nf} shr $addr:m8, <cl>",
    mcfmt = "EVEX.128.66.MAP4.W0.NF D3 /5(addr) disp8*1 \
        | EVEX.128.MAP4.W0.NF D3 /5(addr) disp8*1 \
        | EVEX.128.MAP4.W1.NF D3 /5(addr) disp8*1 \
        | EVEX.128.MAP4.W0.NF D2 /5(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ShrNfMf {
    pub cl: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
}
