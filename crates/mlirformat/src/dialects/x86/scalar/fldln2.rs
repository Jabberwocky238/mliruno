use super::*;

/// `fldln2`（无操作数）
#[mlir::op(
    "x86.fldln2",
    asmfmt = "fldln2",
    mcfmt = "D9 ED"
)]
#[derive(PartialEq)]
pub struct Fldln2 {
    pub x87: ValueId,
    #[dtype]
    pub x87_out: X87,
}
