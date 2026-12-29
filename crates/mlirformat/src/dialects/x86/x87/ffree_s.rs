use super::*;

/// `ffree`（x87 的 st(i)）
#[mlir::op(
    "x86.ffree_s",
    asmfmt = "ffree $st:st1",
    mcfmt = "DD /0(st)"
)]
#[derive(PartialEq)]
pub struct FfreeS {
    pub x87: ValueId,
    pub st: u8,
    #[dtype]
    pub x87_out: X87,
}
