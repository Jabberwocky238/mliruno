use super::*;

/// `fsub`（x87 的 st(i)、写死的操作数）
#[mlir::op(
    "x86.fsub_sf",
    asmfmt = "fsub $st:st1, <st>",
    mcfmt = "DC /5(st)"
)]
#[derive(PartialEq)]
pub struct FsubSf {
    pub x87: ValueId,
    pub st: u8,
    #[dtype]
    pub x87_out: X87,
}
