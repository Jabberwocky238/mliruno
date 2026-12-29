use super::*;

/// `cmpxchg8b`（内存）
#[mlir::op(
    "x86.cmpxchg8b_m",
    asmfmt = "cmpxchg8b $addr:m64 \
        | lock cmpxchg8b $addr:m64",
    mcfmt = "0F C7 /1(addr) \
        | F0 0F C7 /1(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Cmpxchg8bM {
    pub eax: ValueId,
    pub ebx: ValueId,
    pub ecx: ValueId,
    pub edx: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub eax_out: Gpr,
    #[dtype]
    pub edx_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
