use super::*;

/// `clac`（无操作数）
#[mlir::op(
    "x86.clac",
    asmfmt = "clac",
    mcfmt = "0F 01 CA"
)]
#[derive(PartialEq)]
pub struct Clac {
    #[dtype]
    pub eflags: Eflags,
}
