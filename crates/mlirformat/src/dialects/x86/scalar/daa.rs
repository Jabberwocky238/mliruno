use super::*;

/// `daa`（无操作数）
#[mlir::op(
    "x86.daa",
    asmfmt = "daa",
    mcfmt = "27 N.E."
)]
#[derive(PartialEq)]
pub struct Daa {
    pub al: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub al_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
