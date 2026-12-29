use super::*;

/// `cvtss2si`（寄存器、寄存器）
#[mlir::op(
    "x86.cvtss2si_rr",
    asmfmt = "cvtss2si $dst:r64, $src1:xmm2 \
        | cvtss2si $dst:r32, $src1:xmm2",
    mcfmt = "F3 REX.W 0F 2D /r(dst, src1) \
        | F3 0F 2D /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct Cvtss2siRr {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
