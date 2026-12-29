use super::*;

/// `rcr`（内存、立即数）
#[mlir::op(
    "x86.rcr_evex_mi",
    asmfmt = "{evex} rcr $addr:m16, $imm:imm8 \
        | {evex} rcr $addr:m32, $imm:imm8 \
        | {evex} rcr $addr:m64, $imm:imm8 \
        | {evex} rcr $addr:m8, $imm:imm8",
    mcfmt = "EVEX.128.66.MAP4.W0 C1 /3(addr) ib(imm) disp8*1 \
        | EVEX.128.MAP4.W0 C1 /3(addr) ib(imm) disp8*1 \
        | EVEX.128.MAP4.W1 C1 /3(addr) ib(imm) disp8*1 \
        | EVEX.128.MAP4.W0 C0 /3(addr) ib(imm) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct RcrEvexMi {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
