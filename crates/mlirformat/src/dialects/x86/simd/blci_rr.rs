use super::*;

/// `blci`（寄存器、寄存器）
#[mlir::op(
    "x86.blci_rr",
    asmfmt = "blci $dst:r32, $src1:r32 \
        | blci $dst:r64, $src1:r64",
    mcfmt = "XOP.128.09.W0(dst) 02 /6(src1) \
        | XOP.128.09.W1(dst) 02 /6(src1)"
)]
#[derive(PartialEq)]
pub struct BlciRr {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
