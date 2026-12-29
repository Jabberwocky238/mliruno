use super::*;

/// `tcvtrowps2phl`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.tcvtrowps2phl_rrr",
    asmfmt = "tcvtrowps2phl $dst:zmm1, $src1:tmm2, $src2:r32",
    mcfmt = "EVEX.512.66.0F38.W0(src2) 6D /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct Tcvtrowps2phlRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
