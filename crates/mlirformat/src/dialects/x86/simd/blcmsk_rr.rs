use super::*;

/// `blcmsk`（寄存器、寄存器）
#[mlir::op(
    "x86.blcmsk_rr",
    asmfmt = "blcmsk $dst:r32, $src1:r32 \
        | blcmsk $dst:r64, $src1:r64",
    mcfmt = "XOP.128.09.W0(dst) 02 /1(src1) \
        | XOP.128.09.W1(dst) 02 /1(src1)"
)]
#[derive(PartialEq)]
pub struct BlcmskRr {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
