use super::*;

/// `sti`（无操作数）
#[mlir::op(
    "x86.sti",
    asmfmt = "sti",
    mcfmt = "FB"
)]
#[derive(PartialEq)]
pub struct Sti {
    pub flags: ValueId,
    #[dtype]
    pub eflags: Eflags,
}
