use super::*;

/// `fcmovbe`（写死的操作数、x87 的 st(i)）
#[mlir::op(
    "x86.fcmovbe_fs",
    asmfmt = "fcmovbe <st>, $st:st2",
    mcfmt = "DA /2(st)"
)]
#[derive(PartialEq)]
pub struct FcmovbeFs {
    pub x87: ValueId,
    pub st: u8,
    #[dtype]
    pub x87_out: X87,
}
