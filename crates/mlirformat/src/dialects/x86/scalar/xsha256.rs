use super::*;

/// `xsha256`（无操作数）
#[mlir::op(
    "x86.xsha256",
    asmfmt = "xsha256",
    mcfmt = "F3 0F A6 D0"
)]
#[derive(PartialEq)]
pub struct Xsha256 {
    pub rax: ValueId,
    pub rsi: ValueId,
    pub rdi: ValueId,
    #[dtype]
    pub rax_out: Gpr,
    #[dtype]
    pub rsi_out: Gpr,
    #[dtype]
    pub rdi_out: Gpr,
}
