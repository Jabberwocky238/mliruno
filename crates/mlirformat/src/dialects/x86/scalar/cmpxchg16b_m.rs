use super::*;

/// `cmpxchg16b`（内存）
#[mlir::op(
    "x86.cmpxchg16b_m",
    asmfmt = "cmpxchg16b $addr:m128 \
        | lock cmpxchg16b $addr:m128",
    mcfmt = "REX.W 0F C7 /1(addr) \
        | F0 REX.W 0F C7 /1(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Cmpxchg16bM {
    pub rax: ValueId,
    pub rbx: ValueId,
    pub rcx: ValueId,
    pub rdx: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub rax_out: Gpr,
    #[dtype]
    pub rdx_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
