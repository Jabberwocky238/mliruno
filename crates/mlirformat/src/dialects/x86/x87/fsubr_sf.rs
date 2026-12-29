use super::*;

/// `fsubr`（x87 的 st(i)、写死的操作数）
#[mlir::op(
    "x86.fsubr_sf",
    asmfmt = "fsubr $st:st1, <st>",
    mcfmt = "DC /4(st)"
)]
#[derive(PartialEq)]
pub struct FsubrSf {
    pub x87: ValueId,
    pub st: u8,
    #[dtype]
    pub x87_out: X87,
}
