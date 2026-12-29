use super::*;

/// `fadd`（x87 的 st(i)、写死的操作数）
#[mlir::op(
    "x86.fadd_sf",
    asmfmt = "fadd $st:st1, <st>",
    mcfmt = "DC /0(st)"
)]
#[derive(PartialEq)]
pub struct FaddSf {
    pub x87: ValueId,
    pub st: u8,
    #[dtype]
    pub x87_out: X87,
}
