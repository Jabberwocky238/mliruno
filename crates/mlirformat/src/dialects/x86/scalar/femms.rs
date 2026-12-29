use super::*;

/// `femms`（无操作数）
#[mlir::op(
    "x86.femms",
    asmfmt = "femms",
    mcfmt = "0F 0E"
)]
#[derive(PartialEq)]
pub struct Femms {}
