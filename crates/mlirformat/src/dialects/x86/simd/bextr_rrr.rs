use super::*;

/// `bextr`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.bextr_rrr",
    asmfmt = "bextr $dst:r32, $src1:r32, $src2:r32 \
        | bextr $dst:r64, $src1:r64, $src2:r64 \
        | bextr $dst:r32, $src1:r32, $src2:r32 \
        | bextr $dst:r64, $src1:r64, $src2:r64",
    mcfmt = "VEX.128.0F38.W0(src2) F7 /r(dst, src1) \
        | VEX.128.0F38.W1(src2) F7 /r(dst, src1) \
        | EVEX.128.0F38.W0(src2) F7 /r(dst, src1) \
        | EVEX.128.0F38.W1(src2) F7 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct BextrRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
