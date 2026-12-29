use super::*;

/// `fsubp`（x87 的 st(i)、写死的操作数）
#[mlir::op(
    "x86.fsubp_sf",
    asmfmt = "fsubp $st:st1, <st>",
    mcfmt = "DE /5(st)"
)]
#[derive(PartialEq)]
pub struct FsubpSf {
    pub x87: ValueId,
    pub st: u8,
    #[dtype]
    pub x87_out: X87,
}
