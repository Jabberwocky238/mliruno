use super::*;

/// `aaa`（无操作数）
#[mlir::op(
    "x86.aaa",
    asmfmt = "aaa",
    mcfmt = "37 N.E."
)]
#[derive(PartialEq)]
pub struct Aaa {
    pub al: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub ax_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
