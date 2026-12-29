use super::*;

/// `fcmovnb`（写死的操作数、x87 的 st(i)）
#[mlir::op(
    "x86.fcmovnb_fs",
    asmfmt = "fcmovnb <st>, $st:st2",
    mcfmt = "DB /0(st)"
)]
#[derive(PartialEq)]
pub struct FcmovnbFs {
    pub x87: ValueId,
    pub st: u8,
    #[dtype]
    pub x87_out: X87,
}
