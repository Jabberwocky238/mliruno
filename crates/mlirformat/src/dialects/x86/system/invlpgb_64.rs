use super::*;

/// `invlpgb`（无操作数）
#[mlir::op(
    "x86.invlpgb",
    asmfmt = "invlpgb",
    mcfmt = "0F 01 FE"
)]
#[derive(PartialEq)]
pub struct Invlpgb64 {
    pub rax: ValueId,
    pub edx: ValueId,
}
