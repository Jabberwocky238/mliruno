use super::*;

/// `fld`（x87 的 st(i)）
#[mlir::op(
    "x86.fld_s",
    asmfmt = "fld $st:st1",
    mcfmt = "D9 /0(st)"
)]
#[derive(PartialEq)]
pub struct FldS {
    pub x87: ValueId,
    pub st: u8,
    #[dtype]
    pub x87_out: X87,
}
