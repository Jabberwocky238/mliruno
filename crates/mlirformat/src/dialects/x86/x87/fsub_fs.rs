use super::*;

/// `fsub`（写死的操作数、x87 的 st(i)）
#[mlir::op(
    "x86.fsub_fs",
    asmfmt = "fsub <st>, $st:st2",
    mcfmt = "D8 /4(st)"
)]
#[derive(PartialEq)]
pub struct FsubFs {
    pub x87: ValueId,
    pub st: u8,
    #[dtype]
    pub x87_out: X87,
}
