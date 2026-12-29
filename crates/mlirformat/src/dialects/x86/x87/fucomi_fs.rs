use super::*;

/// `fucomi`（写死的操作数、x87 的 st(i)）
#[mlir::op(
    "x86.fucomi_fs",
    asmfmt = "fucomi <st>, $st:st2",
    mcfmt = "DB /5(st)"
)]
#[derive(PartialEq)]
pub struct FucomiFs {
    pub x87: ValueId,
    pub st: u8,
    #[dtype]
    pub x87_out: X87,
    #[dtype]
    pub eflags: Eflags,
}
