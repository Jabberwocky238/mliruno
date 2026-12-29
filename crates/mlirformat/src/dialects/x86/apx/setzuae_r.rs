use super::*;

/// `setzuae`（寄存器）
#[mlir::op(
    "x86.setzuae_r",
    asmfmt = "setzuae $dst:r8",
    mcfmt = "EVEX.128.F2.MAP4.W0.ND 43 /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SetzuaeR {
    pub src1: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub dst: Gpr,
}
