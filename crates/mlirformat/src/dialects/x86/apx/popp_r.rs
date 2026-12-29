use super::*;

/// `popp`（寄存器）
#[mlir::op(
    "x86.popp_r",
    asmfmt = "popp $dst:r64",
    mcfmt = "REX2 REX.W 58+rd(dst)"
)]
#[derive(PartialEq)]
pub struct PoppR {
    pub rsp: ValueId,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub rsp_out: Gpr,
}
