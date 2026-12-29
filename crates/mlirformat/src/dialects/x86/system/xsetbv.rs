use super::*;

/// `xsetbv`（无操作数）
#[mlir::op(
    "x86.xsetbv",
    asmfmt = "xsetbv",
    mcfmt = "0F 01 D1"
)]
#[derive(PartialEq)]
pub struct Xsetbv {
    pub edx: ValueId,
    pub eax: ValueId,
    pub ecx: ValueId,
}
