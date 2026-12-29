use super::*;

/// `setg`（寄存器）
#[mlir::op(
    "x86.setg_evex_r",
    asmfmt = "{evex} setg $dst:r8",
    mcfmt = "EVEX.128.F2.MAP4.W0 4F /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SetgEvexR {
    pub src1: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub dst: Gpr,
}
