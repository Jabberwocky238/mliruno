use super::*;

/// `setge`（寄存器）
#[mlir::op(
    "x86.setge_evex_r",
    asmfmt = "{evex} setge $dst:r8",
    mcfmt = "EVEX.128.F2.MAP4.W0 4D /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SetgeEvexR {
    pub src1: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub dst: Gpr,
}
