use super::*;

/// `f2xm1`（无操作数）
#[mlir::op(
    "x86.f2xm1",
    asmfmt = "f2xm1",
    mcfmt = "D9 F0"
)]
#[derive(PartialEq)]
pub struct F2xm1 {
    pub x87: ValueId,
    #[dtype]
    pub x87_out: X87,
}
