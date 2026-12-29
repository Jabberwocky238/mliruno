use super::*;

/// `fcmovnbe`（写死的操作数、x87 的 st(i)）
#[mlir::op(
    "x86.fcmovnbe_fs",
    asmfmt = "fcmovnbe <st>, $st:st2",
    mcfmt = "DB /2(st)"
)]
#[derive(PartialEq)]
pub struct FcmovnbeFs {
    pub x87: ValueId,
    pub st: u8,
    #[dtype]
    pub x87_out: X87,
}
