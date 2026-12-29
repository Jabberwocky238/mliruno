use super::*;

/// `fucom`（x87 的 st(i)）
#[mlir::op(
    "x86.fucom_s",
    asmfmt = "fucom $st:st1",
    mcfmt = "DD /4(st)"
)]
#[derive(PartialEq)]
pub struct FucomS {
    pub x87: ValueId,
    pub st: u8,
    #[dtype]
    pub x87_out: X87,
}
