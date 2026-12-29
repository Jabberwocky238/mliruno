use super::*;

/// `fcomi`（写死的操作数、x87 的 st(i)）
#[mlir::op(
    "x86.fcomi_fs",
    asmfmt = "fcomi <st>, $st:st2",
    mcfmt = "DB /6(st)"
)]
#[derive(PartialEq)]
pub struct FcomiFs {
    pub x87: ValueId,
    pub st: u8,
    #[dtype]
    pub x87_out: X87,
    #[dtype]
    pub eflags: Eflags,
}
