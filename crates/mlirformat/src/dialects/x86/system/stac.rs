use super::*;

/// `stac`（无操作数）
#[mlir::op(
    "x86.stac",
    asmfmt = "stac",
    mcfmt = "0F 01 CB"
)]
#[derive(PartialEq)]
pub struct Stac {
    #[dtype]
    pub eflags: Eflags,
}
