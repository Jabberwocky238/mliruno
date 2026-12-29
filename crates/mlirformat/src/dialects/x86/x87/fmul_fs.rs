use super::*;

/// `fmul`（写死的操作数、x87 的 st(i)）
#[mlir::op(
    "x86.fmul_fs",
    asmfmt = "fmul <st>, $st:st2",
    mcfmt = "D8 /1(st)"
)]
#[derive(PartialEq)]
pub struct FmulFs {
    pub x87: ValueId,
    pub st: u8,
    #[dtype]
    pub x87_out: X87,
}
