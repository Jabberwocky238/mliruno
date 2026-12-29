use super::*;

/// `fadd`（写死的操作数、x87 的 st(i)）
#[mlir::op(
    "x86.fadd_fs",
    asmfmt = "fadd <st>, $st:st2",
    mcfmt = "D8 /0(st)"
)]
#[derive(PartialEq)]
pub struct FaddFs {
    pub x87: ValueId,
    pub st: u8,
    #[dtype]
    pub x87_out: X87,
}
