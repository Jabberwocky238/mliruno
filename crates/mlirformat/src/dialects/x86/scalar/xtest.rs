use super::*;

/// `xtest`（无操作数）
#[mlir::op(
    "x86.xtest",
    asmfmt = "xtest",
    mcfmt = "0F 01 D6"
)]
#[derive(PartialEq)]
pub struct Xtest {
    #[dtype]
    pub eflags: Eflags,
}
