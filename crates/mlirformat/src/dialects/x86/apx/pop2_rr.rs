use super::*;

/// `pop2`（寄存器、寄存器）
#[mlir::op(
    "x86.pop2_rr",
    asmfmt = "pop2 $dst:r64, $dst2:r64",
    mcfmt = "EVEX.128.MAP4.W0.ND(dst) 8F /0(dst2)"
)]
#[derive(PartialEq)]
pub struct Pop2Rr {
    pub rsp: ValueId,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub dst2: Gpr,
    #[dtype]
    pub rsp_out: Gpr,
}
