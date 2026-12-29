use super::*;

/// `fucompi`（写死的操作数、x87 的 st(i)）
#[mlir::op(
    "x86.fucompi_fs",
    asmfmt = "fucompi <st>, $st:st2",
    mcfmt = "DF /5(st)"
)]
#[derive(PartialEq)]
pub struct FucompiFs {
    pub x87: ValueId,
    pub st: u8,
    #[dtype]
    pub x87_out: X87,
    #[dtype]
    pub eflags: Eflags,
}
