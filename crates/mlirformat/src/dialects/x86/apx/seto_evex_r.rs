use super::*;

/// `seto`（寄存器）
#[mlir::op(
    "x86.seto_evex_r",
    asmfmt = "{evex} seto $dst:r8",
    mcfmt = "EVEX.128.F2.MAP4.W0 40 /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SetoEvexR {
    pub src1: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub dst: Gpr,
}
