use super::*;

/// `aas`（无操作数）
#[mlir::op(
    "x86.aas",
    asmfmt = "aas",
    mcfmt = "3F N.E."
)]
#[derive(PartialEq)]
pub struct Aas {
    pub al: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub ax_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
