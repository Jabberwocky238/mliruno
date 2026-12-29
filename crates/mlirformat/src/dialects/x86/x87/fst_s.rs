use super::*;

/// `fst`（x87 的 st(i)）
#[mlir::op(
    "x86.fst_s",
    asmfmt = "fst $st:st1",
    mcfmt = "DD /2(st)"
)]
#[derive(PartialEq)]
pub struct FstS {
    pub x87: ValueId,
    pub st: u8,
    #[dtype]
    pub x87_out: X87,
}
