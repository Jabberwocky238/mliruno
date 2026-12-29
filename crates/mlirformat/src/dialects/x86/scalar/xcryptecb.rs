use super::*;

/// `xcryptecb`（无操作数）
#[mlir::op(
    "x86.xcryptecb",
    asmfmt = "xcryptecb",
    mcfmt = "F3 0F A7 C8"
)]
#[derive(PartialEq)]
pub struct Xcryptecb {
    pub rbx: ValueId,
    pub rdx: ValueId,
    pub rsi: ValueId,
    pub rdi: ValueId,
    #[dtype]
    pub rsi_out: Gpr,
    #[dtype]
    pub rdi_out: Gpr,
}
