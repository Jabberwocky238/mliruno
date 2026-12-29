use super::*;

/// `pop2p`（寄存器、寄存器）
#[mlir::op(
    "x86.pop2p_rr",
    asmfmt = "pop2p $dst:r64, $dst2:r64",
    mcfmt = "EVEX.128.MAP4.W1.ND(dst) 8F /0(dst2)"
)]
#[derive(PartialEq)]
pub struct Pop2pRr {
    pub rsp: ValueId,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub dst2: Gpr,
    #[dtype]
    pub rsp_out: Gpr,
}
