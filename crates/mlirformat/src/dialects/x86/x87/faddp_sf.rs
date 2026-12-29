use super::*;

/// `faddp`（x87 的 st(i)、写死的操作数）
#[mlir::op(
    "x86.faddp_sf",
    asmfmt = "faddp $st:st1, <st>",
    mcfmt = "DE /0(st)"
)]
#[derive(PartialEq)]
pub struct FaddpSf {
    pub x87: ValueId,
    pub st: u8,
    #[dtype]
    pub x87_out: X87,
}
