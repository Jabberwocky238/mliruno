use super::*;

/// `fsubrp`（x87 的 st(i)、写死的操作数）
#[mlir::op(
    "x86.fsubrp_sf",
    asmfmt = "fsubrp $st:st1, <st>",
    mcfmt = "DE /4(st)"
)]
#[derive(PartialEq)]
pub struct FsubrpSf {
    pub x87: ValueId,
    pub st: u8,
    #[dtype]
    pub x87_out: X87,
}
