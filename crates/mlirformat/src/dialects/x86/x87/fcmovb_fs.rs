use super::*;

/// `fcmovb`（写死的操作数、x87 的 st(i)）
#[mlir::op(
    "x86.fcmovb_fs",
    asmfmt = "fcmovb <st>, $st:st2",
    mcfmt = "DA /0(st)"
)]
#[derive(PartialEq)]
pub struct FcmovbFs {
    pub x87: ValueId,
    pub st: u8,
    #[dtype]
    pub x87_out: X87,
}
