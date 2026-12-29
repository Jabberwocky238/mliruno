use super::*;

/// `fucompp`（无操作数）
#[mlir::op(
    "x86.fucompp",
    asmfmt = "fucompp",
    mcfmt = "DA E9"
)]
#[derive(PartialEq)]
pub struct Fucompp {
    pub x87: ValueId,
    #[dtype]
    pub x87_out: X87,
}
