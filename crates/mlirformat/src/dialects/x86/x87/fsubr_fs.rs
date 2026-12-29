use super::*;

/// `fsubr`（写死的操作数、x87 的 st(i)）
#[mlir::op(
    "x86.fsubr_fs",
    asmfmt = "fsubr <st>, $st:st2",
    mcfmt = "D8 /5(st)"
)]
#[derive(PartialEq)]
pub struct FsubrFs {
    pub x87: ValueId,
    pub st: u8,
    #[dtype]
    pub x87_out: X87,
}
