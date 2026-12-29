use super::*;

/// `fcmovu`（写死的操作数、x87 的 st(i)）
#[mlir::op(
    "x86.fcmovu_fs",
    asmfmt = "fcmovu <st>, $st:st2",
    mcfmt = "DA /3(st)"
)]
#[derive(PartialEq)]
pub struct FcmovuFs {
    pub x87: ValueId,
    pub st: u8,
    #[dtype]
    pub x87_out: X87,
}
