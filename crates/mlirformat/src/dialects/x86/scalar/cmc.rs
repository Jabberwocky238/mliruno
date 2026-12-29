use super::*;

/// `cmc`（无操作数）
#[mlir::op(
    "x86.cmc",
    asmfmt = "cmc",
    mcfmt = "F5"
)]
#[derive(PartialEq)]
pub struct Cmc {
    pub flags: ValueId,
    #[dtype]
    pub eflags: Eflags,
}
