use super::*;

/// `fcmovnu`（写死的操作数、x87 的 st(i)）
#[mlir::op(
    "x86.fcmovnu_fs",
    asmfmt = "fcmovnu <st>, $st:st2",
    mcfmt = "DB /3(st)"
)]
#[derive(PartialEq)]
pub struct FcmovnuFs {
    pub x87: ValueId,
    pub st: u8,
    #[dtype]
    pub x87_out: X87,
}
