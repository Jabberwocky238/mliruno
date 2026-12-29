use super::*;

/// `fcomp`（x87 的 st(i)）
#[mlir::op(
    "x86.fcomp_s",
    asmfmt = "fcomp $st:st1",
    mcfmt = "D8 /3(st)"
)]
#[derive(PartialEq)]
pub struct FcompS {
    pub x87: ValueId,
    pub st: u8,
    #[dtype]
    pub x87_out: X87,
}
