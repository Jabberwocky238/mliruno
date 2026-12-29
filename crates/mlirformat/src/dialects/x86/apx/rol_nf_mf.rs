use super::*;

/// `rol`（内存、写死的操作数）
#[mlir::op(
    "x86.rol_nf_mf",
    asmfmt = "{nf} rol $addr:m16, <cl> \
        | {nf} rol $addr:m32, <cl> \
        | {nf} rol $addr:m64, <cl> \
        | {nf} rol $addr:m8, <cl>",
    mcfmt = "EVEX.128.66.MAP4.W0.NF D3 /0(addr) disp8*1 \
        | EVEX.128.MAP4.W0.NF D3 /0(addr) disp8*1 \
        | EVEX.128.MAP4.W1.NF D3 /0(addr) disp8*1 \
        | EVEX.128.MAP4.W0.NF D2 /0(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct RolNfMf {
    pub cl: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
}
