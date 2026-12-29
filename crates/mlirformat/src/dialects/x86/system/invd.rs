use super::*;

/// `invd`（无操作数）
#[mlir::op(
    "x86.invd",
    asmfmt = "invd",
    mcfmt = "0F 08"
)]
#[derive(PartialEq)]
pub struct Invd {}
