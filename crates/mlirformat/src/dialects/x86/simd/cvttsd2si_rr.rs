use super::*;

/// `cvttsd2si`（寄存器、寄存器）
#[mlir::op(
    "x86.cvttsd2si_rr",
    asmfmt = "cvttsd2si $dst:r64, $src1:xmm2 \
        | cvttsd2si $dst:r32, $src1:xmm2",
    mcfmt = "F2 REX.W 0F 2C /r(dst, src1) \
        | F2 0F 2C /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct Cvttsd2siRr {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
