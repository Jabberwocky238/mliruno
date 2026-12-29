use super::*;

/// `cvttss2si`（寄存器、寄存器）
#[mlir::op(
    "x86.cvttss2si_rr",
    asmfmt = "cvttss2si $dst:r64, $src1:xmm2 \
        | cvttss2si $dst:r32, $src1:xmm2",
    mcfmt = "F3 REX.W 0F 2C /r(dst, src1) \
        | F3 0F 2C /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct Cvttss2siRr {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
