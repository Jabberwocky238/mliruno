use super::*;

/// `tzmsk`（寄存器、寄存器）
#[mlir::op(
    "x86.tzmsk_rr",
    asmfmt = "tzmsk $dst:r32, $src1:r32 \
        | tzmsk $dst:r64, $src1:r64",
    mcfmt = "XOP.128.09.W0(dst) 01 /4(src1) \
        | XOP.128.09.W1(dst) 01 /4(src1)"
)]
#[derive(PartialEq)]
pub struct TzmskRr {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
