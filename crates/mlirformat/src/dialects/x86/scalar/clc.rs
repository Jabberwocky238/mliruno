use super::*;

/// `clc`（无操作数）
#[mlir::op(
    "x86.clc",
    asmfmt = "clc",
    mcfmt = "F8"
)]
#[derive(PartialEq)]
pub struct Clc {
    pub flags: ValueId,
    #[dtype]
    pub eflags: Eflags,
}
