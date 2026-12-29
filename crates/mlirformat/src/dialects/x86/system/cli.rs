use super::*;

/// `cli`（无操作数）
#[mlir::op(
    "x86.cli",
    asmfmt = "cli",
    mcfmt = "FA"
)]
#[derive(PartialEq)]
pub struct Cli {
    pub flags: ValueId,
    #[dtype]
    pub eflags: Eflags,
}
