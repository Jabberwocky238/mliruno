use super::*;

/// `blci`（寄存器、内存）
#[mlir::op(
    "x86.blci_rm",
    asmfmt = "blci $dst:r32, $addr:m32 \
        | blci $dst:r64, $addr:m64",
    mcfmt = "XOP.128.09.W0(dst) 02 /6(addr) \
        | XOP.128.09.W1(dst) 02 /6(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct BlciRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
