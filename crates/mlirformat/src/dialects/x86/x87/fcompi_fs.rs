use super::*;

/// `fcompi`（写死的操作数、x87 的 st(i)）
#[mlir::op(
    "x86.fcompi_fs",
    asmfmt = "fcompi <st>, $st:st2",
    mcfmt = "DF /6(st)"
)]
#[derive(PartialEq)]
pub struct FcompiFs {
    pub x87: ValueId,
    pub st: u8,
    #[dtype]
    pub x87_out: X87,
    #[dtype]
    pub eflags: Eflags,
}
