use super::*;

/// `setl`（寄存器）
#[mlir::op(
    "x86.setl_evex_r",
    asmfmt = "{evex} setl $dst:r8",
    mcfmt = "EVEX.128.F2.MAP4.W0 4C /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SetlEvexR {
    pub src1: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub dst: Gpr,
}
