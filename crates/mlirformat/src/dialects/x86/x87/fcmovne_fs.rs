use super::*;

/// `fcmovne`（写死的操作数、x87 的 st(i)）
#[mlir::op(
    "x86.fcmovne_fs",
    asmfmt = "fcmovne <st>, $st:st2",
    mcfmt = "DB /1(st)"
)]
#[derive(PartialEq)]
pub struct FcmovneFs {
    pub x87: ValueId,
    pub st: u8,
    #[dtype]
    pub x87_out: X87,
}
