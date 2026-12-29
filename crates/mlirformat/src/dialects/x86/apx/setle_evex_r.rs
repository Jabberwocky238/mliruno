use super::*;

/// `setle`（寄存器）
#[mlir::op(
    "x86.setle_evex_r",
    asmfmt = "{evex} setle $dst:r8",
    mcfmt = "EVEX.128.F2.MAP4.W0 4E /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SetleEvexR {
    pub src1: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub dst: Gpr,
}
