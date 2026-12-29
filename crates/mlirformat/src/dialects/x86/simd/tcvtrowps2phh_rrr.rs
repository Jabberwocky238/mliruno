use super::*;

/// `tcvtrowps2phh`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.tcvtrowps2phh_rrr",
    asmfmt = "tcvtrowps2phh $dst:zmm1, $src1:tmm2, $src2:r32",
    mcfmt = "EVEX.512.0F38.W0(src2) 6D /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct Tcvtrowps2phhRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
