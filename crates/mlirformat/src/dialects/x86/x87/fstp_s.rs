use super::*;

/// `fstp`（x87 的 st(i)）
#[mlir::op(
    "x86.fstp_s",
    asmfmt = "fstp $st:st1",
    mcfmt = "DD /3(st)"
)]
#[derive(PartialEq)]
pub struct FstpS {
    pub x87: ValueId,
    pub st: u8,
    #[dtype]
    pub x87_out: X87,
}
