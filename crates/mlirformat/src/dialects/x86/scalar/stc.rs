use super::*;

/// `stc`（无操作数）
#[mlir::op(
    "x86.stc",
    asmfmt = "stc",
    mcfmt = "F9"
)]
#[derive(PartialEq)]
pub struct Stc {
    pub flags: ValueId,
    #[dtype]
    pub eflags: Eflags,
}
