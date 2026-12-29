use super::*;

/// `andn`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.andn_rrr",
    asmfmt = "andn $dst:r32, $src1:r32, $src2:r32 \
        | andn $dst:r64, $src1:r64, $src2:r64 \
        | andn $dst:r32, $src1:r32, $src2:r32 \
        | andn $dst:r64, $src1:r64, $src2:r64",
    mcfmt = "VEX.128.0F38.W0(src1) F2 /r(dst, src2) \
        | VEX.128.0F38.W1(src1) F2 /r(dst, src2) \
        | EVEX.128.0F38.W0(src1) F2 /r(dst, src2) \
        | EVEX.128.0F38.W1(src1) F2 /r(dst, src2)"
)]
#[derive(PartialEq)]
pub struct AndnRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
