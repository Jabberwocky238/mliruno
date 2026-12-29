use super::*;

/// `tzmsk`（寄存器、内存）
#[mlir::op(
    "x86.tzmsk_rm",
    asmfmt = "tzmsk $dst:r32, $addr:m32 \
        | tzmsk $dst:r64, $addr:m64",
    mcfmt = "XOP.128.09.W0(dst) 01 /4(addr) \
        | XOP.128.09.W1(dst) 01 /4(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct TzmskRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
