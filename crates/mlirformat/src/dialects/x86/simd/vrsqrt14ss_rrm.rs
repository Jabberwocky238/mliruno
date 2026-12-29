use super::*;

/// `vrsqrt14ss`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vrsqrt14ss_rrm",
    asmfmt = "vrsqrt14ss $dst:xmm1 {k1}{z}, $src1:xmm2, $addr:m32",
    mcfmt = "EVEX.LIG.66.0F38.W0(src1) 4F /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vrsqrt14ssRrm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub zero: bool,
    #[dtype]
    pub dst: Vreg,
}
