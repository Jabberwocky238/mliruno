use super::*;

/// `xcryptctr`（无操作数）
#[mlir::op(
    "x86.xcryptctr",
    asmfmt = "xcryptctr",
    mcfmt = "F3 0F A7 D8"
)]
#[derive(PartialEq)]
pub struct Xcryptctr {
    pub rbx: ValueId,
    pub rdx: ValueId,
    pub rsi: ValueId,
    pub rdi: ValueId,
    #[dtype]
    pub rsi_out: Gpr,
    #[dtype]
    pub rdi_out: Gpr,
}
