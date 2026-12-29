use super::*;

/// `blcfill`（寄存器、寄存器）
#[mlir::op(
    "x86.blcfill_rr",
    asmfmt = "blcfill $dst:r32, $src1:r32 \
        | blcfill $dst:r64, $src1:r64",
    mcfmt = "XOP.128.09.W0(dst) 01 /1(src1) \
        | XOP.128.09.W1(dst) 01 /1(src1)"
)]
#[derive(PartialEq)]
pub struct BlcfillRr {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
