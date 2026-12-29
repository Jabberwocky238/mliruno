use super::*;

/// `setssbsy`（无操作数）
#[mlir::op(
    "x86.setssbsy",
    asmfmt = "setssbsy",
    mcfmt = "F3 0F 01 E8"
)]
#[derive(PartialEq)]
pub struct Setssbsy {}
