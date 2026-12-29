use super::*;

/// `pvalidate`（无操作数）
#[mlir::op(
    "x86.pvalidate",
    asmfmt = "pvalidate",
    mcfmt = "F2 0F 01 FF N.E."
)]
#[derive(PartialEq)]
pub struct Pvalidate32 {
    pub eax: ValueId,
    pub ecx: ValueId,
    pub edx: ValueId,
    #[dtype]
    pub eax_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
