use super::*;

/// `setzube`（寄存器）
#[mlir::op(
    "x86.setzube_r",
    asmfmt = "setzube $dst:r8",
    mcfmt = "EVEX.128.F2.MAP4.W0.ND 46 /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SetzubeR {
    pub src1: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub dst: Gpr,
}
