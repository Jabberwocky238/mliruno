use super::*;

/// `encls`（无操作数）
#[mlir::op(
    "x86.encls",
    asmfmt = "encls",
    mcfmt = "0F 01 CF"
)]
#[derive(PartialEq)]
pub struct Encls {}
