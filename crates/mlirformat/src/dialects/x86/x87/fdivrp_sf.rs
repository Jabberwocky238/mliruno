use super::*;

/// `fdivrp`（x87 的 st(i)、写死的操作数）
#[mlir::op(
    "x86.fdivrp_sf",
    asmfmt = "fdivrp $st:st1, <st>",
    mcfmt = "DE /6(st)"
)]
#[derive(PartialEq)]
pub struct FdivrpSf {
    pub x87: ValueId,
    pub st: u8,
    #[dtype]
    pub x87_out: X87,
}
