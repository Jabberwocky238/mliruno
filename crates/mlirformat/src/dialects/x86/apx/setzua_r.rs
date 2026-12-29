use super::*;

/// `setzua`（寄存器）
#[mlir::op(
    "x86.setzua_r",
    asmfmt = "setzua $dst:r8",
    mcfmt = "EVEX.128.F2.MAP4.W0.ND 47 /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SetzuaR {
    pub src1: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub dst: Gpr,
}
