use super::*;

/// `setzune`（寄存器）
#[mlir::op(
    "x86.setzune_r",
    asmfmt = "setzune $dst:r8",
    mcfmt = "EVEX.128.F2.MAP4.W0.ND 45 /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SetzuneR {
    pub src1: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub dst: Gpr,
}
