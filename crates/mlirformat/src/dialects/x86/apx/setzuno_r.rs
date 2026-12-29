use super::*;

/// `setzuno`（寄存器）
#[mlir::op(
    "x86.setzuno_r",
    asmfmt = "setzuno $dst:r8",
    mcfmt = "EVEX.128.F2.MAP4.W0.ND 41 /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SetzunoR {
    pub src1: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub dst: Gpr,
}
