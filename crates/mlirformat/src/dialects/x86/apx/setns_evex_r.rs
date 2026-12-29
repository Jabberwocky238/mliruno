use super::*;

/// `setns`（寄存器）
#[mlir::op(
    "x86.setns_evex_r",
    asmfmt = "{evex} setns $dst:r8",
    mcfmt = "EVEX.128.F2.MAP4.W0 49 /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SetnsEvexR {
    pub src1: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub dst: Gpr,
}
