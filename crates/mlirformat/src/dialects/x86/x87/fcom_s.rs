use super::*;

/// `fcom`（x87 的 st(i)）
#[mlir::op(
    "x86.fcom_s",
    asmfmt = "fcom $st:st1",
    mcfmt = "D8 /2(st)"
)]
#[derive(PartialEq)]
pub struct FcomS {
    pub x87: ValueId,
    pub st: u8,
    #[dtype]
    pub x87_out: X87,
}
