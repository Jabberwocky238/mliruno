use super::*;

/// `shl`（内存、写死的操作数）
#[mlir::op(
    "x86.shl_nf_mf",
    asmfmt = "{nf} shl $addr:m16, <cl> \
        | {nf} shl $addr:m32, <cl> \
        | {nf} shl $addr:m64, <cl> \
        | {nf} shl $addr:m8, <cl>",
    mcfmt = "EVEX.128.66.MAP4.W0.NF D3 /4(addr) disp8*1 \
        | EVEX.128.MAP4.W0.NF D3 /4(addr) disp8*1 \
        | EVEX.128.MAP4.W1.NF D3 /4(addr) disp8*1 \
        | EVEX.128.MAP4.W0.NF D2 /4(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ShlNfMf {
    pub cl: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
}
