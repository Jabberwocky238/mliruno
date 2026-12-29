use super::*;

/// `wrpkru`（无操作数）
#[mlir::op(
    "x86.wrpkru",
    asmfmt = "wrpkru",
    mcfmt = "0F 01 EF"
)]
#[derive(PartialEq)]
pub struct Wrpkru {
    pub eax: ValueId,
    pub ecx: ValueId,
    pub edx: ValueId,
}
