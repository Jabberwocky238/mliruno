use super::*;

/// `rol`（内存、立即数）
#[mlir::op(
    "x86.rol_nf_mi",
    asmfmt = "{nf} rol $addr:m16, $imm:imm8 \
        | {nf} rol $addr:m32, $imm:imm8 \
        | {nf} rol $addr:m64, $imm:imm8 \
        | {nf} rol $addr:m8, $imm:imm8",
    mcfmt = "EVEX.128.66.MAP4.W0.NF C1 /0(addr) ib(imm) disp8*1 \
        | EVEX.128.MAP4.W0.NF C1 /0(addr) ib(imm) disp8*1 \
        | EVEX.128.MAP4.W1.NF C1 /0(addr) ib(imm) disp8*1 \
        | EVEX.128.MAP4.W0.NF C0 /0(addr) ib(imm) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct RolNfMi {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub imm: i64,
    pub enc: EncVariant,
}
