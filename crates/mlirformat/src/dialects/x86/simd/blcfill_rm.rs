use super::*;

/// `blcfill`（寄存器、内存）
#[mlir::op(
    "x86.blcfill_rm",
    asmfmt = "blcfill $dst:r32, $addr:m32 \
        | blcfill $dst:r64, $addr:m64",
    mcfmt = "XOP.128.09.W0(dst) 01 /1(addr) \
        | XOP.128.09.W1(dst) 01 /1(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct BlcfillRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
