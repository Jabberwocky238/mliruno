use super::*;

/// `setno`（寄存器）
#[mlir::op(
    "x86.setno_evex_r",
    asmfmt = "{evex} setno $dst:r8",
    mcfmt = "EVEX.128.F2.MAP4.W0 41 /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SetnoEvexR {
    pub src1: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub dst: Gpr,
}
