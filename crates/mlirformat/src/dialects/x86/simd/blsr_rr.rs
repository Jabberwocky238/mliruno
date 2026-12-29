use super::*;

/// `blsr`（寄存器、寄存器）
#[mlir::op(
    "x86.blsr_rr",
    asmfmt = "blsr $dst:r32, $src1:r32 \
        | blsr $dst:r64, $src1:r64 \
        | blsr $dst:r32, $src1:r32 \
        | blsr $dst:r64, $src1:r64",
    mcfmt = "VEX.128.0F38.W0(dst) F3 /1(src1) \
        | VEX.128.0F38.W1(dst) F3 /1(src1) \
        | EVEX.128.0F38.W0(dst) F3 /1(src1) \
        | EVEX.128.0F38.W1(dst) F3 /1(src1)"
)]
#[derive(PartialEq)]
pub struct BlsrRr {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
