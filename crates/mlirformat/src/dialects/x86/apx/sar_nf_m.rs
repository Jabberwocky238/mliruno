use super::*;

/// `sar`（内存）
#[mlir::op(
    "x86.sar_nf_m",
    asmfmt = "{nf} sar $addr:m16 \
        | {nf} sar $addr:m32 \
        | {nf} sar $addr:m64 \
        | {nf} sar $addr:m8",
    mcfmt = "EVEX.128.66.MAP4.W0.NF D1 /7(addr) disp8*1 \
        | EVEX.128.MAP4.W0.NF D1 /7(addr) disp8*1 \
        | EVEX.128.MAP4.W1.NF D1 /7(addr) disp8*1 \
        | EVEX.128.MAP4.W0.NF D0 /7(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SarNfM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
}
