use super::*;

/// `blsfill`（寄存器、内存）
#[mlir::op(
    "x86.blsfill_rm",
    asmfmt = "blsfill $dst:r32, $addr:m32 \
        | blsfill $dst:r64, $addr:m64",
    mcfmt = "XOP.128.09.W0(dst) 01 /2(addr) \
        | XOP.128.09.W1(dst) 01 /2(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct BlsfillRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
