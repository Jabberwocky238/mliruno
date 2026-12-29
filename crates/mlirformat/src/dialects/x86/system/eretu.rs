use super::*;

/// `eretu`（无操作数）
#[mlir::op(
    "x86.eretu",
    asmfmt = "eretu",
    mcfmt = "F3 0F 01 CA"
)]
#[derive(PartialEq)]
pub struct Eretu {
    #[dtype]
    pub rsp_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
