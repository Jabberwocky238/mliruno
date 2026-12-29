use super::*;

/// `rcl`（内存）
#[mlir::op(
    "x86.rcl_evex_m",
    asmfmt = "{evex} rcl $addr:m16 \
        | {evex} rcl $addr:m32 \
        | {evex} rcl $addr:m64 \
        | {evex} rcl $addr:m8",
    mcfmt = "EVEX.128.66.MAP4.W0 D1 /2(addr) disp8*1 \
        | EVEX.128.MAP4.W0 D1 /2(addr) disp8*1 \
        | EVEX.128.MAP4.W1 D1 /2(addr) disp8*1 \
        | EVEX.128.MAP4.W0 D0 /2(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct RclEvexM {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
