use super::*;

/// `xcryptofb`（无操作数）
#[mlir::op(
    "x86.xcryptofb",
    asmfmt = "xcryptofb",
    mcfmt = "F3 0F A7 E8"
)]
#[derive(PartialEq)]
pub struct Xcryptofb {
    pub rbx: ValueId,
    pub rdx: ValueId,
    pub rsi: ValueId,
    pub rdi: ValueId,
    #[dtype]
    pub rsi_out: Gpr,
    #[dtype]
    pub rdi_out: Gpr,
}
