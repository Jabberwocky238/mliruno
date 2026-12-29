use super::*;

/// `fmul`（x87 的 st(i)、写死的操作数）
#[mlir::op(
    "x86.fmul_sf",
    asmfmt = "fmul $st:st1, <st>",
    mcfmt = "DC /1(st)"
)]
#[derive(PartialEq)]
pub struct FmulSf {
    pub x87: ValueId,
    pub st: u8,
    #[dtype]
    pub x87_out: X87,
}
