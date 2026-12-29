use super::*;

/// `sahf`（无操作数）
#[mlir::op(
    "x86.sahf",
    asmfmt = "sahf",
    mcfmt = "9E"
)]
#[derive(PartialEq)]
pub struct Sahf {
    pub ax: ValueId,
    #[dtype]
    pub eflags: Eflags,
}
