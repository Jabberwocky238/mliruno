use super::*;

/// `shl`（内存）
#[mlir::op(
    "x86.shl_nf_m",
    asmfmt = "{nf} shl $addr:m16 \
        | {nf} shl $addr:m32 \
        | {nf} shl $addr:m64 \
        | {nf} shl $addr:m8",
    mcfmt = "EVEX.128.66.MAP4.W0.NF D1 /4(addr) disp8*1 \
        | EVEX.128.MAP4.W0.NF D1 /4(addr) disp8*1 \
        | EVEX.128.MAP4.W1.NF D1 /4(addr) disp8*1 \
        | EVEX.128.MAP4.W0.NF D0 /4(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ShlNfM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
}
