use super::*;

/// `fdiv`（写死的操作数、x87 的 st(i)）
#[mlir::op(
    "x86.fdiv_fs",
    asmfmt = "fdiv <st>, $st:st2",
    mcfmt = "D8 /6(st)"
)]
#[derive(PartialEq)]
pub struct FdivFs {
    pub x87: ValueId,
    pub st: u8,
    #[dtype]
    pub x87_out: X87,
}
