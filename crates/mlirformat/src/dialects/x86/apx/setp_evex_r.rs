use super::*;

/// `setp`（寄存器）
#[mlir::op(
    "x86.setp_evex_r",
    asmfmt = "{evex} setp $dst:r8",
    mcfmt = "EVEX.128.F2.MAP4.W0 4A /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SetpEvexR {
    pub src1: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub dst: Gpr,
}
