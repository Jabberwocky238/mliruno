use super::*;

/// `fdiv`（x87 的 st(i)、写死的操作数）
#[mlir::op(
    "x86.fdiv_sf",
    asmfmt = "fdiv $st:st1, <st>",
    mcfmt = "DC /7(st)"
)]
#[derive(PartialEq)]
pub struct FdivSf {
    pub x87: ValueId,
    pub st: u8,
    #[dtype]
    pub x87_out: X87,
}
