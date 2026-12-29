use super::*;

/// `xsha1`（无操作数）
#[mlir::op(
    "x86.xsha1",
    asmfmt = "xsha1",
    mcfmt = "F3 0F A6 C8"
)]
#[derive(PartialEq)]
pub struct Xsha1 {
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
