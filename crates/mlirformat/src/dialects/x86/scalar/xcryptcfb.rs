use super::*;

/// `xcryptcfb`（无操作数）
#[mlir::op(
    "x86.xcryptcfb",
    asmfmt = "xcryptcfb",
    mcfmt = "F3 0F A7 E0"
)]
#[derive(PartialEq)]
pub struct Xcryptcfb {
    pub rbx: ValueId,
    pub rdx: ValueId,
    pub rsi: ValueId,
    pub rdi: ValueId,
    #[dtype]
    pub rsi_out: Gpr,
    #[dtype]
    pub rdi_out: Gpr,
}
