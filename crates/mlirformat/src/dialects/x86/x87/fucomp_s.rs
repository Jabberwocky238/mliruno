use super::*;

/// `fucomp`（x87 的 st(i)）
#[mlir::op(
    "x86.fucomp_s",
    asmfmt = "fucomp $st:st1",
    mcfmt = "DD /5(st)"
)]
#[derive(PartialEq)]
pub struct FucompS {
    pub x87: ValueId,
    pub st: u8,
    #[dtype]
    pub x87_out: X87,
}
