use super::*;

/// `xcryptcbc`（无操作数）
#[mlir::op(
    "x86.xcryptcbc",
    asmfmt = "xcryptcbc",
    mcfmt = "F3 0F A7 D0"
)]
#[derive(PartialEq)]
pub struct Xcryptcbc {
    pub rbx: ValueId,
    pub rdx: ValueId,
    pub rsi: ValueId,
    pub rdi: ValueId,
    #[dtype]
    pub rsi_out: Gpr,
    #[dtype]
    pub rdi_out: Gpr,
}
