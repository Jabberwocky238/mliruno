use super::*;

/// `bzhi`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.bzhi_rrr",
    asmfmt = "bzhi $dst:r32, $src1:r32, $src2:r32 \
        | bzhi $dst:r64, $src1:r64, $src2:r64 \
        | bzhi $dst:r32, $src1:r32, $src2:r32 \
        | bzhi $dst:r64, $src1:r64, $src2:r64",
    mcfmt = "VEX.128.0F38.W0(src2) F5 /r(dst, src1) \
        | VEX.128.0F38.W1(src2) F5 /r(dst, src1) \
        | EVEX.128.0F38.W0(src2) F5 /r(dst, src1) \
        | EVEX.128.0F38.W1(src2) F5 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct BzhiRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
