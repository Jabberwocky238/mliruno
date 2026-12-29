use super::*;

/// `setzunp`（寄存器）
#[mlir::op(
    "x86.setzunp_r",
    asmfmt = "setzunp $dst:r8",
    mcfmt = "EVEX.128.F2.MAP4.W0.ND 4B /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SetzunpR {
    pub src1: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub dst: Gpr,
}
