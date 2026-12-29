use super::*;

/// `setzue`（寄存器）
#[mlir::op(
    "x86.setzue_r",
    asmfmt = "setzue $dst:r8",
    mcfmt = "EVEX.128.F2.MAP4.W0.ND 44 /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SetzueR {
    pub src1: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub dst: Gpr,
}
