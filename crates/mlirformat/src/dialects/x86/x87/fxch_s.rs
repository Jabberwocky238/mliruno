use super::*;

/// `fxch`（x87 的 st(i)）
#[mlir::op(
    "x86.fxch_s",
    asmfmt = "fxch $st:st1",
    mcfmt = "D9 /1(st)"
)]
#[derive(PartialEq)]
pub struct FxchS {
    pub x87: ValueId,
    pub st: u8,
    #[dtype]
    pub x87_out: X87,
}
