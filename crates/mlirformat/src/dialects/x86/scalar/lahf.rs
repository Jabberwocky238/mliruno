use super::*;

/// `lahf`（无操作数）
#[mlir::op(
    "x86.lahf",
    asmfmt = "lahf",
    mcfmt = "9F"
)]
#[derive(PartialEq)]
pub struct Lahf {
    pub flags: ValueId,
    #[dtype]
    pub ax_out: Gpr,
}
