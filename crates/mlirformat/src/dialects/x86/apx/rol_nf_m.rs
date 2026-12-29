use super::*;

/// `rol`（内存）
#[mlir::op(
    "x86.rol_nf_m",
    asmfmt = "{nf} rol $addr:m16 \
        | {nf} rol $addr:m32 \
        | {nf} rol $addr:m64 \
        | {nf} rol $addr:m8",
    mcfmt = "EVEX.128.66.MAP4.W0.NF D1 /0(addr) disp8*1 \
        | EVEX.128.MAP4.W0.NF D1 /0(addr) disp8*1 \
        | EVEX.128.MAP4.W1.NF D1 /0(addr) disp8*1 \
        | EVEX.128.MAP4.W0.NF D0 /0(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct RolNfM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
}
