use super::*;

/// `rcl`（内存、立即数）
#[mlir::op(
    "x86.rcl_evex_mi",
    asmfmt = "{evex} rcl $addr:m16, $imm:imm8 \
        | {evex} rcl $addr:m32, $imm:imm8 \
        | {evex} rcl $addr:m64, $imm:imm8 \
        | {evex} rcl $addr:m8, $imm:imm8",
    mcfmt = "EVEX.128.66.MAP4.W0 C1 /2(addr) ib(imm) disp8*1 \
        | EVEX.128.MAP4.W0 C1 /2(addr) ib(imm) disp8*1 \
        | EVEX.128.MAP4.W1 C1 /2(addr) ib(imm) disp8*1 \
        | EVEX.128.MAP4.W0 C0 /2(addr) ib(imm) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct RclEvexMi {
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
