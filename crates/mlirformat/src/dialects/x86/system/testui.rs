use super::*;

/// `testui`（无操作数）
#[mlir::op(
    "x86.testui",
    asmfmt = "testui",
    mcfmt = "F3 0F 01 ED"
)]
#[derive(PartialEq)]
pub struct Testui {
    #[dtype]
    pub eflags: Eflags,
}
