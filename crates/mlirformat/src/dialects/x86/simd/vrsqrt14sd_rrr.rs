use super::*;

/// `vrsqrt14sd`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vrsqrt14sd_rrr",
    asmfmt = "vrsqrt14sd $dst:xmm1 {k1}{z}, $src1:xmm2, $src2:xmm3",
    mcfmt = "EVEX.LIG.66.0F38.W1(src1) 4F /r(dst, src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vrsqrt14sdRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    #[dtype]
    pub dst: Vreg,
}
