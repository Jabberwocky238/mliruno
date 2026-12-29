use super::*;

/// `cld`（无操作数）
#[mlir::op(
    "x86.cld",
    asmfmt = "cld",
    mcfmt = "FC"
)]
#[derive(PartialEq)]
pub struct Cld {}
