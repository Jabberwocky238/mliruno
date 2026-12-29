use super::*;

/// `tcvtrowps2bf16l`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.tcvtrowps2bf16l_rrr",
    asmfmt = "tcvtrowps2bf16l $dst:zmm1, $src1:tmm2, $src2:r32",
    mcfmt = "EVEX.512.F3.0F38.W0(src2) 6D /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct Tcvtrowps2bf16lRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
