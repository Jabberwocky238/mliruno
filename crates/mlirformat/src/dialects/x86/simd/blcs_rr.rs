use super::*;

/// `blcs`（寄存器、寄存器）
#[mlir::op(
    "x86.blcs_rr",
    asmfmt = "blcs $dst:r32, $src1:r32 \
        | blcs $dst:r64, $src1:r64",
    mcfmt = "XOP.128.09.W0(dst) 01 /3(src1) \
        | XOP.128.09.W1(dst) 01 /3(src1)"
)]
#[derive(PartialEq)]
pub struct BlcsRr {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
