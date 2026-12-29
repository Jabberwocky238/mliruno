use super::*;

/// `blsic`（寄存器、寄存器）
#[mlir::op(
    "x86.blsic_rr",
    asmfmt = "blsic $dst:r32, $src1:r32 \
        | blsic $dst:r64, $src1:r64",
    mcfmt = "XOP.128.09.W0(dst) 01 /6(src1) \
        | XOP.128.09.W1(dst) 01 /6(src1)"
)]
#[derive(PartialEq)]
pub struct BlsicRr {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
