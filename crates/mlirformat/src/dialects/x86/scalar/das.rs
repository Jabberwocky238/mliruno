use super::*;

/// `das`（无操作数）
#[mlir::op(
    "x86.das",
    asmfmt = "das",
    mcfmt = "2F N.E."
)]
#[derive(PartialEq)]
pub struct Das {
    pub al: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub al_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
