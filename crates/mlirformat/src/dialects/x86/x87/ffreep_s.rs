use super::*;

/// `ffreep`（x87 的 st(i)）
#[mlir::op(
    "x86.ffreep_s",
    asmfmt = "ffreep $st:st1",
    mcfmt = "DF /0(st)"
)]
#[derive(PartialEq)]
pub struct FfreepS {
    pub x87: ValueId,
    pub st: u8,
    #[dtype]
    pub x87_out: X87,
}
