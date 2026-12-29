use super::*;

/// `fcmove`（写死的操作数、x87 的 st(i)）
#[mlir::op(
    "x86.fcmove_fs",
    asmfmt = "fcmove <st>, $st:st2",
    mcfmt = "DA /1(st)"
)]
#[derive(PartialEq)]
pub struct FcmoveFs {
    pub x87: ValueId,
    pub st: u8,
    #[dtype]
    pub x87_out: X87,
}
