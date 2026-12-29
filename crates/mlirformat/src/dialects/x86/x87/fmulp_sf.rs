use super::*;

/// `fmulp`（x87 的 st(i)、写死的操作数）
#[mlir::op(
    "x86.fmulp_sf",
    asmfmt = "fmulp $st:st1, <st>",
    mcfmt = "DE /1(st)"
)]
#[derive(PartialEq)]
pub struct FmulpSf {
    pub x87: ValueId,
    pub st: u8,
    #[dtype]
    pub x87_out: X87,
}
