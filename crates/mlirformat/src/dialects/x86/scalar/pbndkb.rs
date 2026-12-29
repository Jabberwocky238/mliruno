use super::*;

/// `pbndkb`（无操作数）
#[mlir::op(
    "x86.pbndkb",
    asmfmt = "pbndkb",
    mcfmt = "0F 01 C7"
)]
#[derive(PartialEq)]
pub struct Pbndkb {
    pub rbx: ValueId,
    pub rcx: ValueId,
    #[dtype]
    pub rax_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
