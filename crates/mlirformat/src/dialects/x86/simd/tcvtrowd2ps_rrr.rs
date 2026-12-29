use super::*;

/// `tcvtrowd2ps`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.tcvtrowd2ps_rrr",
    asmfmt = "tcvtrowd2ps $dst:zmm1, $src1:tmm2, $src2:r32",
    mcfmt = "EVEX.512.F3.0F38.W0(src2) 4A /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct Tcvtrowd2psRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
