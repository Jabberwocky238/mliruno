use super::*;

/// `fdivr`（x87 的 st(i)、写死的操作数）
#[mlir::op(
    "x86.fdivr_sf",
    asmfmt = "fdivr $st:st1, <st>",
    mcfmt = "DC /6(st)"
)]
#[derive(PartialEq)]
pub struct FdivrSf {
    pub x87: ValueId,
    pub st: u8,
    #[dtype]
    pub x87_out: X87,
}
