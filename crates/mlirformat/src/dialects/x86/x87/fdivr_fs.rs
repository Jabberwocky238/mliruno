use super::*;

/// `fdivr`（写死的操作数、x87 的 st(i)）
#[mlir::op(
    "x86.fdivr_fs",
    asmfmt = "fdivr <st>, $st:st2",
    mcfmt = "D8 /7(st)"
)]
#[derive(PartialEq)]
pub struct FdivrFs {
    pub x87: ValueId,
    pub st: u8,
    #[dtype]
    pub x87_out: X87,
}
